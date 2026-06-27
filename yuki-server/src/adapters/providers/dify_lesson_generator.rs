use crate::core::ports::LessonGenerator;
use async_trait::async_trait;
use base64::{engine::general_purpose, Engine as _};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DifyConfig {
    pub api_key: String,
    pub endpoint: String,
    pub workflow_id: String,
}

#[derive(Clone)]
pub struct DifyLessonGenerator {
    client: Client,
    config: DifyConfig,
}

#[derive(Serialize)]
struct DifyWorkflowRequest {
    #[serde(rename = "workflow_id")]
    workflow_id: String,
    inputs: serde_json::Value,
    #[serde(rename = "response_mode")]
    response_mode: &'static str,
    user: &'static str,
}

#[derive(Deserialize)]
struct DifyWorkflowResponse {
    data: DifyResponseData,
}

#[derive(Deserialize)]
struct DifyResponseData {
    outputs: serde_json::Value,
}

impl DifyLessonGenerator {
    pub fn new(config: DifyConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    /// 直接传入图片字节调用Dify多模态工作流，一步生成课程JSON
    pub async fn generate_from_image(&self, image_bytes: &[u8]) -> anyhow::Result<Value> {
        let image_base64 = general_purpose::STANDARD.encode(image_bytes);
        let image_data_url = format!("data:image/png;base64,{}", image_base64);

        let request = DifyWorkflowRequest {
            workflow_id: self.config.workflow_id.clone(),
            inputs: serde_json::json!({
                "image": image_data_url
            }),
            response_mode: "blocking",
            user: "yuki-reading-server",
        };

        let resp = self
            .client
            .post(&self.config.endpoint)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?
            .json::<DifyWorkflowResponse>()
            .await?;

        // 假设Dify工作流输出直接包含符合格式的lesson字段，按需调整
        Ok(resp
            .data
            .outputs
            .get("lesson")
            .ok_or_else(|| anyhow::anyhow!("Dify response missing lesson field"))?
            .clone())
    }
}

#[async_trait]
impl LessonGenerator for DifyLessonGenerator {
    async fn generate_lesson_json(&self, ocr_text: &str) -> anyhow::Result<Value> {
        // 兼容现有接口，纯文本输入模式
        let request = DifyWorkflowRequest {
            workflow_id: self.config.workflow_id.clone(),
            inputs: serde_json::json!({
                "text": ocr_text
            }),
            response_mode: "blocking",
            user: "yuki-reading-server",
        };

        let resp = self
            .client
            .post(&self.config.endpoint)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?
            .json::<DifyWorkflowResponse>()
            .await?;

        Ok(resp
            .data
            .outputs
            .get("lesson")
            .ok_or_else(|| anyhow::anyhow!("Dify response missing lesson field"))?
            .clone())
    }
}
