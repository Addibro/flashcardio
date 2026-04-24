use rusqlite::{Connection, params};
use std::sync::Mutex;

pub struct Db(pub Mutex<Connection>);

impl Db {
    pub fn new(path: &str) -> Self {
        let conn = Connection::open(path).expect("failed to open db");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS modules (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS documents (
                id TEXT PRIMARY KEY,
                module_id TEXT NOT NULL REFERENCES modules(id) ON DELETE CASCADE,
                filename TEXT NOT NULL,
                raw_text TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS cards (
                id TEXT PRIMARY KEY,
                module_id TEXT NOT NULL REFERENCES modules(id) ON DELETE CASCADE,
                document_id TEXT REFERENCES documents(id),
                question TEXT NOT NULL,
                answer TEXT NOT NULL,
                difficulty_level TEXT NOT NULL DEFAULT 'medium',
                difficulty INTEGER NOT NULL DEFAULT 0,
                next_review_at TEXT,
                ease_factor REAL NOT NULL DEFAULT 2.5,
                interval INTEGER NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );
            PRAGMA foreign_keys = ON;"
        ).expect("failed to init tables");
        Self(Mutex::new(conn))
    }
}

// --- Projects ---

pub fn create_project(db: &Db, id: &str, name: &str, description: &str, created_at: &str) {
    let conn = db.0.lock().unwrap();
    conn.execute(
        "INSERT INTO projects (id, name, description, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, name, description, created_at],
    ).unwrap();
}

pub fn list_projects(db: &Db) -> Vec<serde_json::Value> {
    let conn = db.0.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT p.id, p.name, p.description, p.created_at,
                (SELECT COUNT(*) FROM modules m WHERE m.project_id = p.id) as module_count,
                (SELECT COUNT(*) FROM cards c JOIN modules m ON c.module_id = m.id WHERE m.project_id = p.id) as card_count
         FROM projects p ORDER BY p.created_at DESC"
    ).unwrap();
    stmt.query_map([], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "name": row.get::<_, String>(1)?,
            "description": row.get::<_, String>(2)?,
            "created_at": row.get::<_, String>(3)?,
            "module_count": row.get::<_, i64>(4)?,
            "card_count": row.get::<_, i64>(5)?,
        }))
    }).unwrap().filter_map(|r| r.ok()).collect()
}

pub fn delete_project(db: &Db, id: &str) {
    let conn = db.0.lock().unwrap();
    // Cascade: cards → documents → modules → project
    conn.execute("DELETE FROM cards WHERE module_id IN (SELECT id FROM modules WHERE project_id = ?1)", params![id]).unwrap();
    conn.execute("DELETE FROM documents WHERE module_id IN (SELECT id FROM modules WHERE project_id = ?1)", params![id]).unwrap();
    conn.execute("DELETE FROM modules WHERE project_id = ?1", params![id]).unwrap();
    conn.execute("DELETE FROM projects WHERE id = ?1", params![id]).unwrap();
}

// --- Modules ---

pub fn create_module(db: &Db, id: &str, project_id: &str, name: &str, description: &str, created_at: &str) {
    let conn = db.0.lock().unwrap();
    conn.execute(
        "INSERT INTO modules (id, project_id, name, description, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, project_id, name, description, created_at],
    ).unwrap();
}

pub fn list_modules(db: &Db, project_id: &str) -> Vec<serde_json::Value> {
    let conn = db.0.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT m.id, m.name, m.description, m.created_at, COUNT(c.id) as card_count
         FROM modules m LEFT JOIN cards c ON c.module_id = m.id
         WHERE m.project_id = ?1 GROUP BY m.id ORDER BY m.created_at DESC"
    ).unwrap();
    stmt.query_map(params![project_id], |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "name": row.get::<_, String>(1)?,
            "description": row.get::<_, String>(2)?,
            "created_at": row.get::<_, String>(3)?,
            "card_count": row.get::<_, i64>(4)?,
        }))
    }).unwrap().filter_map(|r| r.ok()).collect()
}

pub fn delete_module(db: &Db, id: &str) {
    let conn = db.0.lock().unwrap();
    conn.execute("DELETE FROM cards WHERE module_id = ?1", params![id]).unwrap();
    conn.execute("DELETE FROM documents WHERE module_id = ?1", params![id]).unwrap();
    conn.execute("DELETE FROM modules WHERE id = ?1", params![id]).unwrap();
}

// --- Documents ---

pub fn create_document(db: &Db, id: &str, module_id: &str, filename: &str, raw_text: &str, created_at: &str) {
    let conn = db.0.lock().unwrap();
    conn.execute(
        "INSERT INTO documents (id, module_id, filename, raw_text, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, module_id, filename, raw_text, created_at],
    ).unwrap();
}

// --- Cards ---

pub fn create_card(db: &Db, id: &str, module_id: &str, document_id: Option<&str>, question: &str, answer: &str, difficulty_level: &str, created_at: &str) {
    let conn = db.0.lock().unwrap();
    conn.execute(
        "INSERT INTO cards (id, module_id, document_id, question, answer, difficulty_level, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, module_id, document_id, question, answer, difficulty_level, created_at],
    ).unwrap();
}

pub fn list_cards(db: &Db, module_id: &str, due_only: bool, difficulty_level: Option<&str>) -> Vec<serde_json::Value> {
    let conn = db.0.lock().unwrap();
    let mut conditions = vec!["module_id = ?1".to_string()];
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(module_id.to_string())];

    if due_only {
        conditions.push("(next_review_at IS NULL OR next_review_at <= datetime('now'))".into());
    }
    if let Some(level) = difficulty_level {
        conditions.push(format!("difficulty_level = ?{}", param_values.len() + 1));
        param_values.push(Box::new(level.to_string()));
    }

    let order = if due_only { "next_review_at ASC" } else { "created_at DESC" };
    let sql = format!(
        "SELECT id, question, answer, difficulty_level, difficulty, next_review_at, ease_factor, interval, reps, created_at
         FROM cards WHERE {} ORDER BY {}", conditions.join(" AND "), order
    );

    let mut stmt = conn.prepare(&sql).unwrap();
    let params: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();
    stmt.query_map(params.as_slice(), |row| {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "question": row.get::<_, String>(1)?,
            "answer": row.get::<_, String>(2)?,
            "difficulty_level": row.get::<_, String>(3)?,
            "difficulty": row.get::<_, i32>(4)?,
            "next_review_at": row.get::<_, Option<String>>(5)?,
            "ease_factor": row.get::<_, f64>(6)?,
            "interval": row.get::<_, i32>(7)?,
            "reps": row.get::<_, i32>(8)?,
            "created_at": row.get::<_, String>(9)?,
        }))
    }).unwrap().filter_map(|r| r.ok()).collect()
}

pub fn update_card(db: &Db, id: &str, question: &str, answer: &str) {
    let conn = db.0.lock().unwrap();
    conn.execute("UPDATE cards SET question = ?1, answer = ?2 WHERE id = ?3", params![question, answer, id]).unwrap();
}

pub fn delete_card(db: &Db, id: &str) {
    let conn = db.0.lock().unwrap();
    conn.execute("DELETE FROM cards WHERE id = ?1", params![id]).unwrap();
}

pub fn review_card(db: &Db, id: &str, quality: i32) {
    let conn = db.0.lock().unwrap();
    let mut stmt = conn.prepare("SELECT ease_factor, interval, reps FROM cards WHERE id = ?1").unwrap();
    let (ef, interval, reps): (f64, i32, i32) = stmt.query_row(params![id], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    }).unwrap();

    let (new_interval, new_reps, new_ef) = if quality < 3 {
        (1, 0, ef)
    } else {
        let new_ef = (ef + 0.1 - (5.0 - quality as f64) * (0.08 + (5.0 - quality as f64) * 0.02)).max(1.3);
        let new_interval = match reps {
            0 => 1,
            1 => 6,
            _ => (interval as f64 * new_ef).round() as i32,
        };
        (new_interval, reps + 1, new_ef)
    };

    conn.execute(
        "UPDATE cards SET ease_factor = ?1, interval = ?2, reps = ?3, difficulty = ?4,
         next_review_at = datetime('now', '+' || ?2 || ' days') WHERE id = ?5",
        params![new_ef, new_interval, new_reps, quality, id],
    ).unwrap();
}
