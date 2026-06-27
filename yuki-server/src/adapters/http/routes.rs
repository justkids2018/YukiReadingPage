use crate::{
    adapters::http::errors::ApiError,
    core::use_cases::{CreateLearningTaskCommand, GenerateLessonCommand, LearningTaskUseCase},
    shared::ApiResponse,
};
use axum::{
    extract::{Multipart, Path, State},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub learning_tasks: Arc<LearningTaskUseCase>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    ok: bool,
    service: &'static str,
}

#[derive(Debug, Serialize)]
struct CreateTaskResponse {
    id: Uuid,
    status: String,
}

#[derive(Debug, Deserialize)]
struct GenerateLessonRequest {
    ocr_text: String,
}

pub fn create_routes(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/health", get(health))
        .route("/api/tasks", get(list_tasks).post(create_task))
        .route("/api/tasks/:id", get(get_task))
        .route("/api/tasks/:id/lesson", post(generate_lesson))
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        service: "yuki-server",
    })
}

async fn create_task(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<ApiResponse<CreateTaskResponse>>, ApiError> {
    let mut file_name = None;
    let mut image_bytes: Vec<u8> = Vec::new();

    while let Some(field) = multipart.next_field().await? {
        if field.name() == Some("image") {
            file_name = field.file_name().map(ToOwned::to_owned);
            image_bytes = field.bytes().await?.to_vec();
            break;
        }
    }

    if image_bytes.is_empty() {
        return Err(ApiError::bad_request("missing image file"));
    }

    let task = state
        .learning_tasks
        .create_from_image(CreateLearningTaskCommand {
            source_image_name: file_name,
            image_bytes,
        })
        .await?;

    Ok(Json(ApiResponse {
        data: CreateTaskResponse {
            id: task.id,
            status: task.status,
        },
    }))
}

async fn list_tasks(
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<crate::core::entities::LearningTask>>>, ApiError> {
    let tasks = state.learning_tasks.list_recent().await?;
    Ok(Json(ApiResponse { data: tasks }))
}

async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<crate::core::entities::LearningTask>>, ApiError> {
    let task = state
        .learning_tasks
        .get(id)
        .await?
        .ok_or_else(|| ApiError::not_found("task not found"))?;

    Ok(Json(ApiResponse { data: task }))
}

async fn generate_lesson(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<GenerateLessonRequest>,
) -> Result<Json<ApiResponse<crate::core::entities::LearningTask>>, ApiError> {
    let task = state
        .learning_tasks
        .generate_lesson(GenerateLessonCommand {
            id,
            ocr_text: payload.ocr_text,
        })
        .await?;

    Ok(Json(ApiResponse { data: task }))
}
