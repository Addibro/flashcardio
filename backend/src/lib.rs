pub mod db;
pub mod llm;
pub mod parser;
pub mod routes;

use axum::{extract::DefaultBodyLimit, routing::{delete, get, post, put}, Router};
use std::sync::Arc;
use tower_http::cors::CorsLayer;

pub struct AppState {
    pub db: db::Db,
    pub llm_config: llm::LlmConfig,
}

pub fn build_app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/projects", post(routes::create_project).get(routes::list_projects))
        .route("/api/projects/{id}", delete(routes::delete_project))
        .route("/api/projects/{id}/modules", post(routes::create_module).get(routes::list_modules))
        .route("/api/modules/{id}", delete(routes::delete_module))
        .route("/api/modules/{id}/upload", post(routes::upload_document))
        .route("/api/modules/{id}/cards", get(routes::list_cards))
        .route("/api/cards/{id}", put(routes::update_card).delete(routes::delete_card))
        .route("/api/cards/{id}/review", post(routes::review_card))
        .layer(DefaultBodyLimit::max(50 * 1024 * 1024))
        .layer(CorsLayer::permissive())
        .with_state(state)
}
