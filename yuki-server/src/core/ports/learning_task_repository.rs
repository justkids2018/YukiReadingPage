use crate::core::entities::{LearningTask, OcrResult};
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait LearningTaskRepository: Send + Sync {
    async fn create_ocr_completed(
        &self,
        source_image_name: Option<String>,
        ocr_result: OcrResult,
    ) -> anyhow::Result<LearningTask>;

    async fn list_recent(&self, limit: i64) -> anyhow::Result<Vec<LearningTask>>;

    async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<LearningTask>>;

    async fn save_lesson(
        &self,
        id: Uuid,
        lesson_json: serde_json::Value,
    ) -> anyhow::Result<LearningTask>;
}
