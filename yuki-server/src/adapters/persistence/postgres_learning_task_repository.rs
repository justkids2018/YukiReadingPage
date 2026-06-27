use crate::core::{
    entities::{LearningTask, OcrResult},
    ports::LearningTaskRepository,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone)]
pub struct PostgresLearningTaskRepository {
    pool: PgPool,
}

impl PostgresLearningTaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct LearningTaskRow {
    id: Uuid,
    status: String,
    source_image_name: Option<String>,
    ocr_text: Option<String>,
    ocr_blocks: serde_json::Value,
    lesson_json: Option<serde_json::Value>,
    error_message: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<LearningTaskRow> for LearningTask {
    fn from(row: LearningTaskRow) -> Self {
        Self {
            id: row.id,
            status: row.status,
            source_image_name: row.source_image_name,
            ocr_text: row.ocr_text,
            ocr_blocks: row.ocr_blocks,
            lesson_json: row.lesson_json,
            error_message: row.error_message,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl LearningTaskRepository for PostgresLearningTaskRepository {
    async fn create_ocr_completed(
        &self,
        source_image_name: Option<String>,
        ocr_result: OcrResult,
    ) -> anyhow::Result<LearningTask> {
        let row = sqlx::query_as::<_, LearningTaskRow>(
            r#"
            INSERT INTO learning_tasks (status, source_image_name, ocr_text, ocr_blocks)
            VALUES ($1, $2, $3, $4)
            RETURNING id, status, source_image_name, ocr_text, ocr_blocks, lesson_json, error_message, created_at, updated_at
            "#,
        )
        .bind("ocr_completed")
        .bind(source_image_name)
        .bind(ocr_result.text)
        .bind(ocr_result.blocks)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    async fn list_recent(&self, limit: i64) -> anyhow::Result<Vec<LearningTask>> {
        let rows = sqlx::query_as::<_, LearningTaskRow>(
            r#"
            SELECT id, status, source_image_name, ocr_text, ocr_blocks, lesson_json, error_message, created_at, updated_at
            FROM learning_tasks
            ORDER BY created_at DESC
            LIMIT $1
            "#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> anyhow::Result<Option<LearningTask>> {
        let row = sqlx::query_as::<_, LearningTaskRow>(
            r#"
            SELECT id, status, source_image_name, ocr_text, ocr_blocks, lesson_json, error_message, created_at, updated_at
            FROM learning_tasks
            WHERE id = $1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    async fn save_lesson(
        &self,
        id: Uuid,
        lesson_json: serde_json::Value,
    ) -> anyhow::Result<LearningTask> {
        let row = sqlx::query_as::<_, LearningTaskRow>(
            r#"
            UPDATE learning_tasks
            SET status = 'lesson_completed', lesson_json = $2, updated_at = now()
            WHERE id = $1
            RETURNING id, status, source_image_name, ocr_text, ocr_blocks, lesson_json, error_message, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(lesson_json)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }
}
