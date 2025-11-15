#![allow(deprecated)]
use std::fs;

use assert_cmd::Command;
use assert_cmd::cargo::cargo_bin;
use uuid::Uuid;

fn run_script(script: &[&str]) -> Vec<String> {
    let (_, result) = run_script_ex(None, script, true);
    result
}

fn run_script_ex(db_path: Option<&str>, script: &[&str], clean: bool) -> (String, Vec<String>) {
    let db_path = if let Some(db_path) = db_path {
        db_path.to_string()
    } else {
        Uuid::new_v4().to_string()
    };

    let input = script.join("\n") + "\n" + ".exit\n";
    let output = Command::new(cargo_bin!())
        .arg(db_path.as_str())
        .write_stdin(input)
        .output()
        .unwrap();

    let stdout = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect();
    if clean {
        let _ = fs::remove_file(db_path.clone());
    }
    (db_path, stdout)
}

#[test]
fn test_insert_and_select() {
    let result = run_script(&["insert 1 user1 person1@example.com", "select"]);
    assert_eq!(
        result,
        vec![
            "db > Executed.",
            "db > (1, user1, person1@example.com)",
            "Executed.",
            "db > "
        ]
    )
}

#[test]
fn test_table_full() {
    let scripts = (1..1402)
        .collect::<Vec<u32>>()
        .into_iter()
        .map(|i| format!("insert {} user{} person{}@example.com", i, i, i))
        .collect::<Vec<String>>();
    let result = run_script(&scripts.iter().map(|s| s.as_str()).collect::<Vec<&str>>());

    assert!(result.len() >= 2);
    assert_eq!(result[result.len() - 2], "db > Error: Table full.");
}

#[test]
fn test_insert_max_length_string() {
    let long_username = "a".repeat(32);
    let long_email = "a".repeat(255);
    let result = run_script(&[
        format!("insert 1 {} {}", long_username, long_email).as_str(),
        "select",
    ]);
    let selected_row = format!("db > (1, {}, {})", long_username, long_email);
    let expected = vec![
        "db > Executed.",
        selected_row.as_str(),
        "Executed.",
        "db > ",
    ];
    assert_eq!(result, expected);
}

#[test]
fn test_insert_oversized_length_string() {
    let long_username = "a".repeat(33);
    let long_email = "a".repeat(256);
    let result = run_script(&[
        format!("insert 1 {} {}", long_username, long_email).as_str(),
        "select",
    ]);
    let expected = vec!["db > String is too long.", "db > Executed.", "db > "];
    assert_eq!(result, expected);
}

#[test]
fn test_insert_negative_id() {
    let result = run_script(&["insert -1 test test@example.com", "select"]);
    let expected = vec!["db > Invalid id number.", "db > Executed.", "db > "];
    assert_eq!(result, expected);
}

#[test]
fn test_persistence_storage() {
    let (db_path, result1) = run_script_ex(None, &["insert 1 user1 person1@example.com"], false);
    assert_eq!(result1, vec!["db > Executed.", "db > "]);
    let (_, result2) = run_script_ex(Some(db_path.as_str()), &["select"], true);
    assert_eq!(
        result2,
        vec!["db > (1, user1, person1@example.com)", "Executed.", "db > "]
    );
}
