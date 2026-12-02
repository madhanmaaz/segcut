mod ffmpeg;
mod paths;

use crate::server::{Response, ServerState, TaskData};
use serde_json::json;
use tokio::{sync::Semaphore, task::JoinSet};
use tokio_util::sync::CancellationToken;

pub async fn run_task(data: TaskData, state: ServerState, cancel: CancellationToken) {
    let total = data.parts.len().max(1);
    let limit = state.max_parallel_segments();
    let semaphore = std::sync::Arc::new(Semaphore::new(limit));
    let mut jobs = JoinSet::new();

    for (index, part) in data.parts.iter().cloned().enumerate() {
        if cancel.is_cancelled() {
            break;
        }

        let task = data.clone();
        let task_state = state.clone();
        let task_cancel = cancel.child_token();
        let permits = semaphore.clone();

        jobs.spawn(async move {
            let _permit = tokio::select! {
                _ = task_cancel.cancelled() => return,
                permit = permits.acquire_owned() => match permit {
                    Ok(permit) => permit,
                    Err(_) => return,
                }
            };

            let output = match paths::segment_path(
                &task_state.download_dir(),
                &task.filename,
                &part.start,
                &part.end,
            ) {
                Ok(path) => path,
                Err(error) => {
                    task_state.emit(Response::event(false, "SEGMENT_STATUS", json!({
                        "tabId":task.tab_id,"frameId":task.frame_id,
                        "segmentId":part.segment_id,"status":"FAILED","error":error.to_string()
                    }), "Invalid output filename"));
                    return;
                }
            };

            if tokio::fs::metadata(&output).await.is_ok() {
                task_state.emit(Response::event(true, "SEGMENT_STATUS", json!({
                    "tabId":task.tab_id,"frameId":task.frame_id,
                    "segmentId":part.segment_id,"filename":task.filename,"status":"DONE"
                }), "Segment already downloaded"));
                return;
            }

            task_state.emit(Response::event(true, "SEGMENT_STATUS", json!({
                "tabId":task.tab_id,"frameId":task.frame_id,"segmentId":part.segment_id,
                "filename":task.filename,"start":part.start,"end":part.end,"status":"STARTED"
            }), "Segment started"));

            let result = ffmpeg::run_segment(
                &task_state.ffmpeg_path,
                &task.video_url,
                &part.start,
                &part.end,
                &output,
                &task.headers,
                &task,
                &part.segment_id,
                index,
                total,
                &task_state,
                &task_cancel,
            ).await;

            match result {
                Ok(()) => task_state.emit(Response::event(true, "SEGMENT_STATUS", json!({
                    "tabId":task.tab_id,"frameId":task.frame_id,
                    "segmentId":part.segment_id,"status":"DONE"
                }), "Segment completed")),
                Err(error) => {
                    let _ = tokio::fs::remove_file(&output).await;
                    let status = if task_cancel.is_cancelled() { "CANCELLED" } else { "FAILED" };
                    task_state.emit(Response::event(false, "SEGMENT_STATUS", json!({
                        "tabId":task.tab_id,"frameId":task.frame_id,
                        "segmentId":part.segment_id,"status":status,"error":error.to_string()
                    }), "Segment failed"));
                }
            }
        });
    }

    while jobs.join_next().await.is_some() {}
    state.emit(Response::event(
        true,
        "ALERT",
        json!({"tabId":data.tab_id,"frameId":data.frame_id,"taskDone":true}),
        "Task completed",
    ));
}
