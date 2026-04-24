use axum::{
    extract::{Multipart, Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::{db, llm, parser, AppState};

// --- Projects ---

#[derive(Deserialize)]
pub struct CreateProject {
    name: String,
    #[serde(default)]
    description: String,
}

pub async fn create_project(State(state): State<Arc<AppState>>, Json(body): Json<CreateProject>) -> (StatusCode, Json<serde_json::Value>) {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    db::create_project(&state.db, &id, &body.name, &body.description, &now);
    (StatusCode::CREATED, Json(serde_json::json!({"id": id})))
}

pub async fn list_projects(State(state): State<Arc<AppState>>) -> Json<Vec<serde_json::Value>> {
    Json(db::list_projects(&state.db))
}

pub async fn delete_project(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> StatusCode {
    db::delete_project(&state.db, &id);
    StatusCode::NO_CONTENT
}

// --- Modules ---

#[derive(Deserialize)]
pub struct CreateModule {
    name: String,
    #[serde(default)]
    description: String,
}

pub async fn create_module(State(state): State<Arc<AppState>>, Path(project_id): Path<String>, Json(body): Json<CreateModule>) -> (StatusCode, Json<serde_json::Value>) {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    db::create_module(&state.db, &id, &project_id, &body.name, &body.description, &now);
    (StatusCode::CREATED, Json(serde_json::json!({"id": id})))
}

pub async fn list_modules(State(state): State<Arc<AppState>>, Path(project_id): Path<String>) -> Json<Vec<serde_json::Value>> {
    Json(db::list_modules(&state.db, &project_id))
}

pub async fn delete_module(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> StatusCode {
    db::delete_module(&state.db, &id);
    StatusCode::NO_CONTENT
}

// --- Upload & Cards (under modules) ---

pub async fn upload_document(
    State(state): State<Arc<AppState>>,
    Path(module_id): Path<String>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    let mut file_data: Option<(String, Vec<u8>)> = None;
    let mut difficulty_config = llm::DifficultyConfig::default();

    while let Some(field) = multipart.next_field().await
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))? {
        match field.name().unwrap_or("") {
            "file" => {
                let filename = field.file_name().unwrap_or("unknown").to_string();
                let bytes = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                file_data = Some((filename, bytes.to_vec()));
            }
            "difficulty" => {
                let text = field.text().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                difficulty_config = serde_json::from_str(&text)
                    .map_err(|e| (StatusCode::BAD_REQUEST, format!("invalid difficulty config: {e}")))?;
            }
            _ => {}
        }
    }

    let (filename, bytes) = file_data.ok_or((StatusCode::BAD_REQUEST, "no file uploaded".into()))?;
    let text = parser::extract_text(&filename, &bytes).map_err(|e| (StatusCode::BAD_REQUEST, e))?;

    let doc_id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    db::create_document(&state.db, &doc_id, &module_id, &filename, &text, &now);

    let leveled = llm::generate_flashcards(&state.llm_config, &text, &difficulty_config)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let mut card_count = 0;
    for (level, cards) in [("easy", &leveled.easy), ("medium", &leveled.medium), ("hard", &leveled.hard)] {
        for card in cards {
            let card_id = uuid::Uuid::new_v4().to_string();
            let card_now = chrono::Utc::now().to_rfc3339();
            db::create_card(&state.db, &card_id, &module_id, Some(&doc_id), &card.question, &card.answer, level, &card_now);
            card_count += 1;
        }
    }

    Ok((StatusCode::CREATED, Json(serde_json::json!({
        "document_id": doc_id,
        "cards_generated": card_count,
    }))))
}

#[derive(Deserialize)]
pub struct CardsQuery {
    #[serde(default)]
    due: Option<bool>,
    #[serde(default)]
    difficulty_level: Option<String>,
}

pub async fn list_cards(
    State(state): State<Arc<AppState>>,
    Path(module_id): Path<String>,
    Query(q): Query<CardsQuery>,
) -> Json<Vec<serde_json::Value>> {
    Json(db::list_cards(&state.db, &module_id, q.due.unwrap_or(false), q.difficulty_level.as_deref()))
}

// --- Card operations ---

#[derive(Deserialize)]
pub struct UpdateCard { question: String, answer: String }

pub async fn update_card(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(body): Json<UpdateCard>) -> StatusCode {
    db::update_card(&state.db, &id, &body.question, &body.answer);
    StatusCode::NO_CONTENT
}

pub async fn delete_card(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> StatusCode {
    db::delete_card(&state.db, &id);
    StatusCode::NO_CONTENT
}

#[derive(Deserialize)]
pub struct ReviewCard { quality: i32 }

pub async fn review_card(State(state): State<Arc<AppState>>, Path(id): Path<String>, Json(body): Json<ReviewCard>) -> StatusCode {
    db::review_card(&state.db, &id, body.quality.clamp(0, 5));
    StatusCode::NO_CONTENT
}
