#[cfg(test)]
mod db_tests {
    use flashcards_backend::db::*;

    fn test_db() -> Db { Db::new(":memory:") }

    #[test]
    fn create_and_list_projects() {
        let db = test_db();
        create_project(&db, "p1", "Rust", "Learn Rust", "2025-01-01T00:00:00Z");
        let projects = list_projects(&db);
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0]["name"], "Rust");
        assert_eq!(projects[0]["module_count"], 0);
        assert_eq!(projects[0]["card_count"], 0);
    }

    #[test]
    fn delete_project_cascades() {
        let db = test_db();
        create_project(&db, "p1", "Rust", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Basics", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q", "A", "medium", "2025-01-01T00:00:00Z");
        delete_project(&db, "p1");
        assert_eq!(list_projects(&db).len(), 0);
        assert_eq!(list_modules(&db, "p1").len(), 0);
        assert_eq!(list_cards(&db, "m1", false, None).len(), 0);
    }

    #[test]
    fn create_and_list_modules() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Chapter 1", "Intro", "2025-01-01T00:00:00Z");
        let modules = list_modules(&db, "p1");
        assert_eq!(modules.len(), 1);
        assert_eq!(modules[0]["name"], "Chapter 1");
        assert_eq!(modules[0]["card_count"], 0);
    }

    #[test]
    fn module_card_count() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q1", "A1", "easy", "2025-01-01T00:00:00Z");
        create_card(&db, "c2", "m1", None, "Q2", "A2", "hard", "2025-01-01T00:00:00Z");
        let modules = list_modules(&db, "p1");
        assert_eq!(modules[0]["card_count"], 2);
    }

    #[test]
    fn delete_module_cascades() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q", "A", "medium", "2025-01-01T00:00:00Z");
        delete_module(&db, "m1");
        assert_eq!(list_modules(&db, "p1").len(), 0);
        assert_eq!(list_cards(&db, "m1", false, None).len(), 0);
    }

    #[test]
    fn create_and_list_cards() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "What is Rust?", "A systems language", "easy", "2025-01-01T00:00:00Z");
        let cards = list_cards(&db, "m1", false, None);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0]["question"], "What is Rust?");
        assert_eq!(cards[0]["difficulty_level"], "easy");
    }

    #[test]
    fn filter_cards_by_difficulty_level() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q1", "A1", "easy", "2025-01-01T00:00:00Z");
        create_card(&db, "c2", "m1", None, "Q2", "A2", "medium", "2025-01-01T00:00:00Z");
        create_card(&db, "c3", "m1", None, "Q3", "A3", "hard", "2025-01-01T00:00:00Z");
        assert_eq!(list_cards(&db, "m1", false, None).len(), 3);
        assert_eq!(list_cards(&db, "m1", false, Some("easy")).len(), 1);
        assert_eq!(list_cards(&db, "m1", false, Some("hard")).len(), 1);
    }

    #[test]
    fn review_card_sm2() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q", "A", "medium", "2025-01-01T00:00:00Z");
        review_card(&db, "c1", 4);
        let cards = list_cards(&db, "m1", false, None);
        assert_eq!(cards[0]["interval"], 1);
        assert_eq!(cards[0]["reps"], 1);
        review_card(&db, "c1", 4);
        let cards = list_cards(&db, "m1", false, None);
        assert_eq!(cards[0]["interval"], 6);
        assert_eq!(cards[0]["reps"], 2);
    }

    #[test]
    fn review_card_fail_resets() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q", "A", "medium", "2025-01-01T00:00:00Z");
        review_card(&db, "c1", 4);
        review_card(&db, "c1", 1);
        let cards = list_cards(&db, "m1", false, None);
        assert_eq!(cards[0]["reps"], 0);
        assert_eq!(cards[0]["interval"], 1);
    }

    #[test]
    fn list_cards_due_only() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q1", "A1", "medium", "2025-01-01T00:00:00Z");
        assert_eq!(list_cards(&db, "m1", true, None).len(), 1);
    }

    #[test]
    fn project_card_count_across_modules() {
        let db = test_db();
        create_project(&db, "p1", "Test", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m1", "p1", "Mod1", "", "2025-01-01T00:00:00Z");
        create_module(&db, "m2", "p1", "Mod2", "", "2025-01-01T00:00:00Z");
        create_card(&db, "c1", "m1", None, "Q1", "A1", "easy", "2025-01-01T00:00:00Z");
        create_card(&db, "c2", "m2", None, "Q2", "A2", "hard", "2025-01-01T00:00:00Z");
        let projects = list_projects(&db);
        assert_eq!(projects[0]["module_count"], 2);
        assert_eq!(projects[0]["card_count"], 2);
    }
}

#[cfg(test)]
mod parser_tests {
    use flashcards_backend::parser::extract_text;

    #[test]
    fn extracts_txt() { assert_eq!(extract_text("notes.txt", b"hello").unwrap(), "hello"); }
    #[test]
    fn rejects_unsupported() { assert!(extract_text("img.png", b"x").is_err()); }
    #[test]
    fn rejects_invalid_utf8() { assert!(extract_text("bad.txt", &[0xFF, 0xFE]).is_err()); }
}

#[cfg(test)]
mod llm_parse_tests {
    use flashcards_backend::llm::{parse_flashcards, parse_leveled_flashcards};

    #[test]
    fn parses_clean_json() {
        let cards = parse_flashcards(r#"[{"question":"Q","answer":"A"}]"#).unwrap();
        assert_eq!(cards.len(), 1);
    }
    #[test]
    fn parses_with_preamble() {
        let cards = parse_flashcards("Here:\n[{\"question\":\"Q\",\"answer\":\"A\"}]").unwrap();
        assert_eq!(cards.len(), 1);
    }
    #[test]
    fn fails_on_garbage() { assert!(parse_flashcards("not json").is_err()); }
    #[test]
    fn parses_leveled() {
        let l = parse_leveled_flashcards(r#"{"easy":[{"question":"E","answer":"A"}],"medium":[],"hard":[{"question":"H","answer":"A"}]}"#).unwrap();
        assert_eq!(l.easy.len(), 1);
        assert_eq!(l.hard.len(), 1);
    }
    #[test]
    fn leveled_fallback() {
        let l = parse_leveled_flashcards(r#"[{"question":"Q","answer":"A"}]"#).unwrap();
        assert_eq!(l.medium.len(), 1);
    }
}
