use crate::core::ports::LessonGenerator;
use async_trait::async_trait;
use serde_json::json;

#[derive(Clone, Default)]
pub struct DeepseekLessonGenerator;

#[async_trait]
impl LessonGenerator for DeepseekLessonGenerator {
    async fn generate_lesson_json(&self, ocr_text: &str) -> anyhow::Result<serde_json::Value> {
        // DeepSeek V4 implementation goes here.
        Ok(json!({
            "title": "Generated Lesson",
            "sourceText": ocr_text,
            "sentences": [{
                "text": ocr_text,
                "translation": "这里会由 DeepSeek 生成中文大白话解释。",
                "explanation": "这里会生成适合孩子理解的讲解。"
            }],
            "words": {},
            "wordDetails": {},
            "phraseDetails": {},
            "questions": []
        }))
    }
}
