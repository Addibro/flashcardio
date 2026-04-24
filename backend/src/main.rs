use std::sync::Arc;
use flashcards_backend::{build_app, db, llm, AppState};

#[tokio::main]
async fn main() {
    let db_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "data/flashcards.db".into());
    let llm_config = llm::LlmConfig::from_env();

    match &llm_config.provider {
        llm::LlmProvider::Ollama { url } => println!("Using Ollama at {url} (model: {})", llm_config.model),
        llm::LlmProvider::OpenRouter { .. } => println!("Using OpenRouter (model: {})", llm_config.model),
    }

    let state = Arc::new(AppState {
        db: db::Db::new(&db_path),
        llm_config,
    });

    let app = build_app(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Backend listening on :3000");
    axum::serve(listener, app).await.unwrap();
}
