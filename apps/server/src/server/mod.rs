mod messages;
mod websocket;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, RwLock, atomic::{AtomicUsize, Ordering}},
};
use serde::{Deserialize, Serialize};
use tokio::sync::{broadcast, Mutex as AsyncMutex};

pub use messages::{Response, TaskData, TaskRequest};

/// User preferences persisted in `~/.config/segcut/config.json`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub download_dir: PathBuf,
    pub max_parallel_segments: usize,
}

// Used by Serde when config.json omits one or more fields.
// An empty download_dir is replaced with the platform user's default in
// load_or_default(), while parallel downloads default to four.
impl Default for AppConfig {
    fn default() -> Self {
        Self {
            download_dir: PathBuf::new(),
            max_parallel_segments: 4,
        }
    }
}

impl AppConfig {
    pub fn load_or_default(path: &Path, default_download_dir: PathBuf) -> Self {
        let mut config = fs::read_to_string(path)
            .ok()
            .and_then(|contents| serde_json::from_str::<Self>(&contents).ok())
            .unwrap_or_else(|| Self {
                download_dir: default_download_dir.clone(),
                max_parallel_segments: 4,
            });

        config.max_parallel_segments = config.max_parallel_segments.clamp(1, 16);
        if config.download_dir.as_os_str().is_empty() {
            config.download_dir = default_download_dir;
        }

        // Create the config file on first launch, and normalize old/invalid values.
        Self::write_to(path, &config);
        config
    }

    fn write_to(path: &Path, config: &Self) {
        if let Some(parent) = path.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                eprintln!("SegCut: unable to create config directory {}: {error}", parent.display());
                return;
            }
        }

        match serde_json::to_vec_pretty(config) {
            Ok(contents) => {
                if let Err(error) = fs::write(path, contents) {
                    eprintln!("SegCut: unable to save config {}: {error}", path.display());
                }
            }
            Err(error) => eprintln!("SegCut: unable to serialize config: {error}"),
        }
    }
}

#[derive(Clone, Debug)]
pub enum UiEvent {
    Message(Response),
    Log(String),
    ClientConnected(bool),
}

#[derive(Clone)]
pub struct ServerState {
    pub download_dir: Arc<RwLock<PathBuf>>,
    pub max_parallel_segments: Arc<AtomicUsize>,
    pub ffmpeg_path: PathBuf,
    pub events: broadcast::Sender<Response>,
    pub ui: async_channel::Sender<UiEvent>,
    pub active_tasks: Arc<AsyncMutex<HashMap<String, tokio_util::sync::CancellationToken>>>,
    pub clients: Arc<Mutex<usize>>,
    config_path: Arc<PathBuf>,
}

impl ServerState {
    pub fn new(
        download_dir: PathBuf,
        max_parallel_segments: usize,
        config_path: PathBuf,
        ui: async_channel::Sender<UiEvent>,
    ) -> Self {
        let (events, _) = broadcast::channel(256);
        Self {
            download_dir: Arc::new(RwLock::new(download_dir)),
            max_parallel_segments: Arc::new(AtomicUsize::new(max_parallel_segments.clamp(1, 16))),
            ffmpeg_path: PathBuf::from("ffmpeg"),
            events,
            ui,
            active_tasks: Arc::new(AsyncMutex::new(HashMap::new())),
            clients: Arc::new(Mutex::new(0)),
            config_path: Arc::new(config_path),
        }
    }

    pub fn set_download_dir(&self, path: PathBuf) {
        if let Ok(mut current) = self.download_dir.write() {
            *current = path;
        }
        self.persist_config();
    }

    pub fn download_dir(&self) -> PathBuf {
        self.download_dir
            .read()
            .map(|path| path.clone())
            .unwrap_or_else(|_| PathBuf::from("."))
    }

    pub fn set_max_parallel_segments(&self, value: usize) {
        self.max_parallel_segments.store(value.clamp(1, 16), Ordering::Relaxed);
        self.persist_config();
    }

    fn persist_config(&self) {
        let config = AppConfig {
            download_dir: self.download_dir(),
            max_parallel_segments: self.max_parallel_segments(),
        };
        AppConfig::write_to(&self.config_path, &config);
    }

    pub fn max_parallel_segments(&self) -> usize {
        self.max_parallel_segments.load(Ordering::Relaxed)
    }

    pub fn emit(&self, response: Response) {
        let _ = self.events.send(response.clone());
        let _ = self.ui.try_send(UiEvent::Message(response));
    }

    pub fn log(&self, message: impl Into<String>) {
        let message = message.into();
        eprintln!("{message}");
        let _ = self.ui.try_send(UiEvent::Log(message));
    }
}

pub async fn run(state: ServerState) -> anyhow::Result<()> {
    use axum::{routing::get, Router};
    use tokio::net::TcpListener;

    let app = Router::new()
        .route("/", get(websocket::handler))
        .with_state(state);
    let listener = TcpListener::bind("127.0.0.1:32510").await?;
    println!("SegCut WebSocket server listening on ws://127.0.0.1:32510");
    axum::serve(listener, app).await?;
    Ok(())
}
