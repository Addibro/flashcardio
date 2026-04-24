# Flashcards

Upload documents, auto-generate flashcards with a local or cloud LLM, and study them with spaced repetition.

## Stack

- **Backend**: Rust (Axum), SQLite
- **Frontend**: React (Vite), TypeScript
- **LLM**: Ollama (local) or OpenRouter (cloud, free tier available)
- **Infra**: Docker Compose

## Quick Start

```bash
docker compose up --build
docker compose exec ollama ollama pull mistral   # first time only
```

Open [http://localhost:5173](http://localhost:5173).

### Using OpenRouter (faster, cloud-based)

Set your API key to use a cloud model instead of local Ollama:

```bash
OPENROUTER_API_KEY=your-key-here docker compose up --build
```

Default model is `google/gemma-4-26b-a4b-it:free`. Override with:

```bash
OPENROUTER_MODEL=meta-llama/llama-4-scout:free
```

## How It Works

1. Create a study project
2. Add modules within a project for different topics
3. Upload a document (`.txt`, `.md`, `.csv`, `.json`, `.pdf`, or code files) to a module
4. The backend sends the text to the LLM, which generates easy/medium/hard flashcards
5. Review cards in study mode — spaced repetition (SM-2) schedules when each card is due next

## Architecture

```
React SPA (:5173)  →  Axum REST API (:3000)  →  SQLite
                            ↓
                    Ollama (:11434) or OpenRouter
```

```
Project
  └── Module (topic / chapter)
        └── Cards (easy / medium / hard)
```

## Corporate Proxy / Custom CA

If you're behind a corporate proxy with a custom CA certificate, place your `.crt` file at `backend/ca-cert.crt`. It will be automatically installed into the backend build container and mounted into the Ollama container.

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/projects` | Create project |
| GET | `/api/projects` | List projects |
| DELETE | `/api/projects/:id` | Delete project + modules + cards |
| POST | `/api/projects/:id/modules` | Create module |
| GET | `/api/projects/:id/modules` | List modules |
| DELETE | `/api/modules/:id` | Delete module + cards |
| POST | `/api/modules/:id/upload` | Upload document, generate cards |
| GET | `/api/modules/:id/cards` | List cards (`?due=true`, `?difficulty_level=easy`) |
| PUT | `/api/cards/:id` | Edit a card |
| DELETE | `/api/cards/:id` | Delete a card |
| POST | `/api/cards/:id/review` | Submit review (quality 0-5) |

## Development

Run backend tests (requires Rust toolchain):

```bash
cd backend && cargo test
```

## Project Structure

```
├── docker-compose.yml
├── data/                  # SQLite DB (bind mount)
├── backend/
│   ├── Dockerfile
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs         # App builder, shared state
│   │   ├── main.rs        # Entrypoint
│   │   ├── db.rs          # SQLite schema + queries + SM-2
│   │   ├── routes.rs      # Axum handlers
│   │   ├── llm.rs         # Ollama + OpenRouter client
│   │   └── parser.rs      # Document text extraction (incl. PDF)
│   └── tests/
│       ├── unit_tests.rs
│       └── integration_tests.rs
└── frontend/
    ├── Dockerfile
    ├── package.json
    └── src/
        ├── main.tsx
        ├── App.tsx            # Project list
        ├── api.ts             # API client
        ├── styles.css
        └── pages/
            ├── ProjectPage.tsx  # Modules list
            ├── ModulePage.tsx   # Cards + upload + difficulty config
            └── StudyPage.tsx    # Study mode with spaced repetition
```
