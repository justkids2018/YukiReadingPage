use crate::{
    adapters::{
        http::{create_routes, routes::AppState},
        persistence::PostgresLearningTaskRepository,
        providers::{DeepseekLessonGenerator, DifyConfig, DifyLessonGenerator, TencentOcrService},
    },
    core::use_cases::LearningTaskUseCase,
};
use axum::Router;
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{env, sync::Arc};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

pub async fn init_database() -> anyhow::Result<PgPool> {
    let database_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/yuki_db".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}

pub fn build_app(pool: PgPool) -> Router {
    let repository = Arc::new(PostgresLearningTaskRepository::new(pool));
    let ocr = Arc::new(TencentOcrService);

    // 优先使用Dify工作流，否则用DeepSeek
    let lesson_generator: Arc<dyn crate::core::ports::LessonGenerator> =
        if let Ok(dify_api_key) = env::var("DIFY_API_KEY") {
            let dify_config = DifyConfig {
                api_key: dify_api_key,
                endpoint: env::var("DIFY_API_ENDPOINT")
                    .unwrap_or_else(|_| "https://api.dify.ai/v1/workflows/run".to_string()),
                workflow_id: env::var("DIFY_WORKFLOW_ID")
                    .expect("DIFY_WORKFLOW_ID must be set when DIFY_API_KEY is present"),
            };
            Arc::new(DifyLessonGenerator::new(dify_config))
        } else {
            Arc::new(DeepseekLessonGenerator)
        };

    let learning_tasks = Arc::new(LearningTaskUseCase::new(repository, ocr, lesson_generator));

    create_routes(AppState { learning_tasks })
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}
