use serde::{Deserialize, Serialize};
use std::time::Duration;

// --- Ollama types ---
#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

// --- OpenAI-compatible types (OpenRouter) ---
#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
}

#[derive(Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMessageResp,
}

#[derive(Deserialize)]
struct ChatMessageResp {
    content: String,
}

// --- Shared types ---
#[derive(Deserialize, Serialize, Clone)]
pub struct Flashcard {
    pub question: String,
    pub answer: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct DifficultyConfig {
    pub easy: u32,
    pub medium: u32,
    pub hard: u32,
}

impl Default for DifficultyConfig {
    fn default() -> Self {
        Self {
            easy: 5,
            medium: 5,
            hard: 5,
        }
    }
}

#[derive(Clone)]
pub struct LeveledCards {
    pub easy: Vec<Flashcard>,
    pub medium: Vec<Flashcard>,
    pub hard: Vec<Flashcard>,
}

pub struct LlmConfig {
    pub provider: LlmProvider,
    pub model: String,
}

pub enum LlmProvider {
    Ollama { url: String },
    OpenRouter { api_key: String },
}

impl LlmConfig {
    pub fn from_env() -> Self {
        if let Ok(api_key) = std::env::var("OPENROUTER_API_KEY") {
            let model = std::env::var("OPENROUTER_MODEL")
                .unwrap_or_else(|_| "google/gemma-4-31b-it:free".into());
            LlmConfig {
                provider: LlmProvider::OpenRouter { api_key },
                model,
            }
        } else {
            let url =
                std::env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".into());
            let model = std::env::var("OLLAMA_MODEL").unwrap_or_else(|_| "mistral".into());
            LlmConfig {
                provider: LlmProvider::Ollama { url },
                model,
            }
        }
    }
}

const MAX_CHUNK_CHARS: usize = 6_000;

fn truncate_text(text: &str) -> &str {
    if text.len() > MAX_CHUNK_CHARS {
        &text[..MAX_CHUNK_CHARS]
    } else {
        text
    }
}

fn build_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| format!("failed to build http client: {e}"))
}

async fn call_llm(
    client: &reqwest::Client,
    config: &LlmConfig,
    prompt: &str,
) -> Result<String, String> {
    match &config.provider {
        LlmProvider::Ollama { url } => {
            let resp = client
                .post(format!("{url}/api/generate"))
                .json(&OllamaRequest {
                    model: config.model.clone(),
                    prompt: prompt.to_string(),
                    stream: false,
                })
                .send()
                .await
                .map_err(|e| format!("ollama request failed: {e}"))?;

            let status = resp.status();
            let body = resp
                .text()
                .await
                .map_err(|e| format!("failed to read response: {e}"))?;
            if !status.is_success() {
                return Err(format!(
                    "ollama returned {status}: {}",
                    &body[..body.len().min(500)]
                ));
            }
            let parsed: OllamaResponse = serde_json::from_str(&body).map_err(|e| {
                format!(
                    "ollama parse failed: {e} — body: {}",
                    &body[..body.len().min(500)]
                )
            })?;
            Ok(parsed.response)
        }
        LlmProvider::OpenRouter { api_key } => {
            let resp = client
                .post("https://openrouter.ai/api/v1/chat/completions")
                .header("Authorization", format!("Bearer {api_key}"))
                .json(&ChatRequest {
                    model: config.model.clone(),
                    messages: vec![ChatMessage {
                        role: "user".into(),
                        content: prompt.to_string(),
                    }],
                })
                .send()
                .await
                .map_err(|e| format!("openrouter request failed: {e}"))?;

            let status = resp.status();
            let body = resp
                .text()
                .await
                .map_err(|e| format!("failed to read response: {e}"))?;
            if !status.is_success() {
                return Err(format!(
                    "openrouter returned {status}: {}",
                    &body[..body.len().min(500)]
                ));
            }
            let parsed: ChatResponse = serde_json::from_str(&body).map_err(|e| {
                format!(
                    "openrouter parse failed: {e} — body: {}",
                    &body[..body.len().min(500)]
                )
            })?;
            parsed
                .choices
                .first()
                .map(|c| c.message.content.clone())
                .ok_or_else(|| "openrouter returned no choices".into())
        }
    }
}

async fn generate_for_level(
    client: &reqwest::Client,
    config: &LlmConfig,
    text: &str,
    level: &str,
    count: u32,
) -> Result<Vec<Flashcard>, String> {
    if count == 0 {
        return Ok(vec![]);
    }

    let description = match level {
        "easy" => "simple definition or fact recall. Questions should be answerable in one sentence. Example: 'What is X?' → 'X is...'",
        "medium" => "questions requiring understanding of how things work or relate to each other. Ask 'why', 'how', or 'compare' questions. Example: 'Why would you use X instead of Y?' or 'How does X affect Y?'",
        "hard" => "scenario-based questions requiring analysis, troubleshooting, or combining multiple concepts. Present a situation and ask what to do, what went wrong, or what the tradeoffs are. Example: 'You have situation A and need to achieve B while considering C — what approach would you take and why?'",
        _ => "general knowledge",
    };

    let prompt = format!(
        "Generate exactly {count} {level} flashcards ({description}) from this text. \
         Return ONLY a JSON array of objects with \"question\" and \"answer\" fields. \
         No markdown, no explanation, just the JSON array.\n\nText:\n{text}"
    );

    let raw = call_llm(client, config, &prompt).await?;
    parse_flashcards(&raw)
}

pub async fn generate_flashcards(
    llm_config: &LlmConfig,
    text: &str,
    config: &DifficultyConfig,
) -> Result<LeveledCards, String> {
    let truncated = truncate_text(text);
    let client = build_client()?;

    // Sequential for cloud APIs (rate limits), concurrent for local Ollama
    if matches!(llm_config.provider, LlmProvider::Ollama { .. }) {
        let (easy, medium, hard) = tokio::join!(
            generate_for_level(&client, llm_config, truncated, "easy", config.easy),
            generate_for_level(&client, llm_config, truncated, "medium", config.medium),
            generate_for_level(&client, llm_config, truncated, "hard", config.hard),
        );
        Ok(LeveledCards {
            easy: easy
                .map_err(|e| eprintln!("easy failed: {e}"))
                .unwrap_or_default(),
            medium: medium
                .map_err(|e| eprintln!("medium failed: {e}"))
                .unwrap_or_default(),
            hard: hard
                .map_err(|e| eprintln!("hard failed: {e}"))
                .unwrap_or_default(),
        })
    } else {
        let easy = generate_for_level(&client, llm_config, truncated, "easy", config.easy).await;
        let medium =
            generate_for_level(&client, llm_config, truncated, "medium", config.medium).await;
        let hard = generate_for_level(&client, llm_config, truncated, "hard", config.hard).await;
        Ok(LeveledCards {
            easy: easy
                .map_err(|e| eprintln!("easy failed: {e}"))
                .unwrap_or_default(),
            medium: medium
                .map_err(|e| eprintln!("medium failed: {e}"))
                .unwrap_or_default(),
            hard: hard
                .map_err(|e| eprintln!("hard failed: {e}"))
                .unwrap_or_default(),
        })
    }
}

#[derive(Deserialize)]
struct LeveledRaw {
    #[serde(default)]
    easy: Vec<Flashcard>,
    #[serde(default)]
    medium: Vec<Flashcard>,
    #[serde(default)]
    hard: Vec<Flashcard>,
}

pub fn parse_leveled_flashcards(raw: &str) -> Result<LeveledCards, String> {
    let trimmed = raw.trim();
    if let Ok(l) = serde_json::from_str::<LeveledRaw>(trimmed) {
        return Ok(LeveledCards {
            easy: l.easy,
            medium: l.medium,
            hard: l.hard,
        });
    }
    if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            if let Ok(l) = serde_json::from_str::<LeveledRaw>(&trimmed[start..=end]) {
                return Ok(LeveledCards {
                    easy: l.easy,
                    medium: l.medium,
                    hard: l.hard,
                });
            }
        }
    }
    if let Ok(cards) = parse_flashcards(trimmed) {
        return Ok(LeveledCards {
            easy: vec![],
            medium: cards,
            hard: vec![],
        });
    }
    Err(format!(
        "failed to parse flashcards from LLM response: {}",
        &trimmed[..trimmed.len().min(200)]
    ))
}

pub fn parse_flashcards(raw: &str) -> Result<Vec<Flashcard>, String> {
    let trimmed = raw.trim();
    if let Ok(cards) = serde_json::from_str::<Vec<Flashcard>>(trimmed) {
        return Ok(cards);
    }
    if let Some(start) = trimmed.find('[') {
        if let Some(end) = trimmed.rfind(']') {
            if let Ok(cards) = serde_json::from_str::<Vec<Flashcard>>(&trimmed[start..=end]) {
                return Ok(cards);
            }
        }
    }
    Err(format!(
        "failed to parse flashcards: {}",
        &trimmed[..trimmed.len().min(200)]
    ))
}
