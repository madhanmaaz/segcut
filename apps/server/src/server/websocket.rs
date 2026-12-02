use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use super::{Response, ServerState, TaskRequest, UiEvent};
use crate::engine;

pub async fn handler(
    State(state): State<ServerState>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    // Accept browser-extension origins and local development clients only.
    if let Some(origin) = headers
        .get(axum::http::header::ORIGIN)
        .and_then(|v| v.to_str().ok())
    {
        let allowed = origin.starts_with("chrome-extension://")
            || origin.starts_with("moz-extension://")
            || origin == "http://127.0.0.1"
            || origin.starts_with("http://127.0.0.1:")
            || origin == "http://localhost"
            || origin.starts_with("http://localhost:");
        if !allowed {
            return (StatusCode::FORBIDDEN, "Origin not allowed").into_response();
        }
    }
    ws.on_upgrade(move |socket| handle_socket(socket, state))
        .into_response()
}

async fn handle_socket(socket: WebSocket, state: ServerState) {
    let (mut sender, mut receiver) = socket.split();
    let mut events = state.events.subscribe();
    {
        let mut count = state.clients.lock().unwrap();
        *count += 1;
        let _ = state.ui.try_send(UiEvent::ClientConnected(true));
    }

    let writer = tokio::spawn(async move {
        while let Ok(event) = events.recv().await {
            let Ok(text) = serde_json::to_string(&event) else {
                continue;
            };
            if sender.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(message)) = receiver.next().await {
        let Message::Text(text) = message else {
            continue;
        };
        let request: TaskRequest = match serde_json::from_str(text.as_str()) {
            Ok(request) => request,
            Err(error) => {
                state.emit(Response::event(
                    false,
                    "ALERT",
                    Value::Null,
                    &format!("Invalid JSON: {error}"),
                ));
                continue;
            }
        };

        match request.kind.as_str() {
            "NEW_TASK" => {
                let tab_id = request.data.tab_id.to_string();
                let mut active = state.active_tasks.lock().await;
                if active.contains_key(&tab_id) {
                    state.emit(Response::event(
                        false,
                        "ALERT",
                        json!({"tabId": request.data.tab_id, "frameId": request.data.frame_id}),
                        "Task already running for this tab",
                    ));
                    continue;
                }
                let cancel = CancellationToken::new();
                active.insert(tab_id.clone(), cancel.clone());
                drop(active);
                state.emit(Response::event(
                    true,
                    "OK",
                    json!({"tabId": request.data.tab_id}),
                    "Task Added",
                ));
                let task_state = state.clone();
                tokio::spawn(async move {
                    engine::run_task(request.data, task_state.clone(), cancel).await;
                    task_state.active_tasks.lock().await.remove(&tab_id);
                });
            }
            "CANCEL_TASK" => {
                let tab_id = request.data.tab_id.to_string();
                if let Some(token) = state.active_tasks.lock().await.get(&tab_id) {
                    token.cancel();
                }
            }
            _ => state.emit(Response::event(
                false,
                "ALERT",
                Value::Null,
                "Unknown message type",
            )),
        }
    }

    writer.abort();
    let mut count = state.clients.lock().unwrap();
    *count = count.saturating_sub(1);
    let _ = state.ui.try_send(UiEvent::ClientConnected(*count > 0));
}
