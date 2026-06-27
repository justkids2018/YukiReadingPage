use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningTask {
    pub id: Uuid,
    pub status: String,
    pub source_image_name: Option<String>,
    pub ocr_text: Option<String>,
    pub ocr_blocks: serde_json::Value,
    pub lesson_json: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct OcrResult {
    pub text: String,
    pub blocks: serde_json::Value,
}
