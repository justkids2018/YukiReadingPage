use crate::core::{entities::OcrResult, ports::OcrService};
use async_trait::async_trait;
use serde_json::json;

#[derive(Clone, Default)]
pub struct TencentOcrService;

#[async_trait]
impl OcrService for TencentOcrService {
    async fn recognize_text(&self, image_bytes: &[u8]) -> anyhow::Result<OcrResult> {
        // Tencent Cloud OCR implementation goes here.
        Ok(OcrResult {
            text: format!(
                "OCR provider is not configured yet. Received {} bytes.",
                image_bytes.len()
            ),
            blocks: json!([]),
        })
    }
}
