use crate::core::entities::OcrResult;
use async_trait::async_trait;

#[async_trait]
pub trait OcrService: Send + Sync {
    async fn recognize_text(&self, image_bytes: &[u8]) -> anyhow::Result<OcrResult>;
}
