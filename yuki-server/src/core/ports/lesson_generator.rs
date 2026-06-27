use async_trait::async_trait;

#[async_trait]
pub trait LessonGenerator: Send + Sync {
    async fn generate_lesson_json(&self, ocr_text: &str) -> anyhow::Result<serde_json::Value>;
}
