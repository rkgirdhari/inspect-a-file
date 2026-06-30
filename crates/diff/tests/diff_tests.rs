use fi_diff::{ChangeType, DiffSummary, FileChange, DiffReport};
use chrono::Utc;
use uuid::Uuid;

#[test]
fn test_change_type_serde() {
    let ct = ChangeType::Added;
    let json = serde_json::to_string(&ct).unwrap();
    assert_eq!(json, "\"added\"");
    let back: ChangeType = serde_json::from_str(&json).unwrap();
    assert_eq!(ct, back);
}

#[test]
fn test_change_type_all_variants() {
    for ct in &[ChangeType::Added, ChangeType::Removed, ChangeType::Modified, ChangeType::Unchanged, ChangeType::Moved] {
        let json = serde_json::to_string(ct).unwrap();
        let back: ChangeType = serde_json::from_str(&json).unwrap();
        assert_eq!(ct, &back, "Roundtrip should preserve variant");
    }
}

#[test]
fn test_diff_summary_construction() {
    let summary = DiffSummary {
        total_changes: 10,
        added: 5,
        removed: 2,
        modified: 3,
        unchanged: 50,
        moved: 0,
        size_delta_bytes: 1024,
        line_delta: 200,
        function_delta: 5,
        complexity_delta: 2.5 as i64,
        languages_added: vec!["Rust".into()],
        languages_removed: vec![],
    };
    assert_eq!(summary.added, 5);
    assert_eq!(summary.removed, 2);
    assert_eq!(summary.total_changes, 10);
}

#[test]
fn test_file_change_serialization() {
    let change = FileChange {
        change_type: ChangeType::Modified,
        left_path: Some("src/main.rs".into()),
        right_path: Some("src/main.rs".into()),
        language: Some("Rust".into()),
    };

    let json = serde_json::to_string(&change).unwrap();
    let back: FileChange = serde_json::from_str(&json).unwrap();
    assert_eq!(change.change_type, back.change_type);
    assert_eq!(change.left_path, back.left_path);
}

#[test]
fn test_diff_report_serialization() {
    let report = DiffReport {
        id: Uuid::new_v4(),
        left_scan_id: Uuid::new_v4(),
        right_scan_id: Uuid::new_v4(),
        left_scan_at: Utc::now(),
        right_scan_at: Utc::now(),
        root_path: "/test/project".into(),
        strategy: "hash".into(),
        summary: DiffSummary {
            total_changes: 0,
            added: 0,
            removed: 0,
            modified: 0,
            unchanged: 10,
            moved: 0,
            size_delta_bytes: 0,
            line_delta: 0,
            function_delta: 0,
            complexity_delta: 0,
            languages_added: vec![],
            languages_removed: vec![],
        },
        changes: vec![],
        generated_at: Utc::now(),
    };

    let json = serde_json::to_string(&report).unwrap();
    let back: DiffReport = serde_json::from_str(&json).unwrap();
    assert_eq!(report.root_path, back.root_path);
    assert_eq!(report.strategy, back.strategy);
}
