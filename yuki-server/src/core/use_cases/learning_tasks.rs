use crate::core::{
    entities::LearningTask,
    ports::{LearningTaskRepository, LessonGenerator, OcrService},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct CreateLearningTaskCommand {
    pub source_image_name: Option<String>,
    pub image_bytes: Vec<u8>,
}

pub struct GenerateLessonCommand {
    pub id: Uuid,
    pub ocr_text: String,
}

#[derive(Clone)]
pub struct LearningTaskUseCase {
    repository: Arc<dyn LearningTaskRepository>,
    ocr: Arc<dyn OcrService>,
    lesson_generator: Arc<dyn LessonGenerator>,
}

impl LearningTaskUseCase {
    pub fn new(
        repository: Arc<dyn LearningTaskRepository>,
        ocr: Arc<dyn OcrService>,
        lesson_generator: Arc<dyn LessonGenerator>,
    ) -> Self {
        Self {
            repository,
            ocr,
            lesson_generator,
        }
    }

    pub async fn create_from_image(
        &self,
        command: CreateLearningTaskCommand,
    ) -> anyhow::Result<LearningTask> {
        let ocr_result = self.ocr.recognize_text(&command.image_bytes).await?;
        self.repository
            .create_ocr_completed(command.source_image_name, ocr_result)
            .await
    }

    pub async fn list_recent(&self) -> anyhow::Result<Vec<LearningTask>> {
        self.repository.list_recent(50).await
    }

    pub async fn get(&self, id: Uuid) -> anyhow::Result<Option<LearningTask>> {
        self.repository.find_by_id(id).await
    }

    pub async fn generate_lesson(
        &self,
        command: GenerateLessonCommand,
    ) -> anyhow::Result<LearningTask> {
        let lesson = self
            .lesson_generator
            .generate_lesson_json(&command.ocr_text)
            .await?;
        self.repository.save_lesson(command.id, lesson).await
    }
}
