use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub start: String,
    pub end: String,
    pub segment_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskData {
    pub tab_id: Value,
    pub frame_id: i64,
    pub video_url: String,
    #[serde(default)]
    pub parts: Vec<Part>,
    #[serde(default)]
    pub headers: String,
    #[serde(default)]
    pub filename: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskRequest {
    #[serde(rename = "type")]
    pub kind: String,
    pub data: TaskData,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Response {
    pub success: bool,
    #[serde(rename = "type")]
    pub kind: String,
    pub data: Value,
    pub error: Value,
    pub message: String,
}

impl Response {
    pub fn event(success: bool, kind: &str, data: Value, message: &str) -> Self {
        Self {
            success,
            kind: kind.into(),
            data,
            error: Value::Null,
            message: message.into(),
        }
    }
}
