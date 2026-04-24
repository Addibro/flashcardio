use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;
use std::sync::Arc;
use flashcards_backend::{build_app, db, AppState};

fn test_state() -> Arc<AppState> {
    Arc::new(AppState {
        db: db::Db::new(":memory:"),
        llm_config: flashcards_backend::llm::LlmConfig {
            provider: flashcards_backend::llm::LlmProvider::Ollama { url: "http://localhost:11434".into() },
            model: "mistral".into(),
        },
    })
}

async fn body_json(body: axum::body::Body) -> serde_json::Value {
    let bytes = body.collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn create_and_list_projects() {
    let state = test_state();
    let app = build_app(state);

    let resp = app.clone().oneshot(
        Request::builder().method("POST").uri("/api/projects")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(r#"{"name":"Test"}"#)).unwrap()
    ).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = app.oneshot(
        Request::builder().uri("/api/projects").body(axum::body::Body::empty()).unwrap()
    ).await.unwrap();
    let json = body_json(resp.into_body()).await;
    assert_eq!(json.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn create_and_list_modules() {
    let state = test_state();
    db::create_project(&state.db, "p1", "Test", "", "2025-01-01T00:00:00Z");
    let app = build_app(state);

    let resp = app.clone().oneshot(
        Request::builder().method("POST").uri("/api/projects/p1/modules")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(r#"{"name":"Chapter 1"}"#)).unwrap()
    ).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = app.oneshot(
        Request::builder().uri("/api/projects/p1/modules").body(axum::body::Body::empty()).unwrap()
    ).await.unwrap();
    let json = body_json(resp.into_body()).await;
    let arr = json.as_array().unwrap();
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["name"], "Chapter 1");
}

#[tokio::test]
async fn delete_module_returns_no_content() {
    let state = test_state();
    db::create_project(&state.db, "p1", "Test", "", "2025-01-01T00:00:00Z");
    db::create_module(&state.db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
    let app = build_app(state);

    let resp = app.oneshot(
        Request::builder().method("DELETE").uri("/api/modules/m1")
            .body(axum::body::Body::empty()).unwrap()
    ).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn list_cards_with_difficulty_filter() {
    let state = test_state();
    db::create_project(&state.db, "p1", "Test", "", "2025-01-01T00:00:00Z");
    db::create_module(&state.db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
    db::create_card(&state.db, "c1", "m1", None, "Q1", "A1", "easy", "2025-01-01T00:00:00Z");
    db::create_card(&state.db, "c2", "m1", None, "Q2", "A2", "hard", "2025-01-01T00:00:00Z");
    let app = build_app(state);

    let resp = app.clone().oneshot(
        Request::builder().uri("/api/modules/m1/cards").body(axum::body::Body::empty()).unwrap()
    ).await.unwrap();
    let json = body_json(resp.into_body()).await;
    assert_eq!(json.as_array().unwrap().len(), 2);

    let resp = app.oneshot(
        Request::builder().uri("/api/modules/m1/cards?difficulty_level=easy").body(axum::body::Body::empty()).unwrap()
    ).await.unwrap();
    let json = body_json(resp.into_body()).await;
    assert_eq!(json.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn review_card_via_api() {
    let state = test_state();
    db::create_project(&state.db, "p1", "Test", "", "2025-01-01T00:00:00Z");
    db::create_module(&state.db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
    db::create_card(&state.db, "c1", "m1", None, "Q", "A", "medium", "2025-01-01T00:00:00Z");
    let app = build_app(state.clone());

    let resp = app.oneshot(
        Request::builder().method("POST").uri("/api/cards/c1/review")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(r#"{"quality":4}"#)).unwrap()
    ).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
    let cards = db::list_cards(&state.db, "m1", false, None);
    assert_eq!(cards[0]["reps"], 1);
}
