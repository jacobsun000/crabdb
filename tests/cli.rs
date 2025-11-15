use assert_cmd::Command;
use assert_cmd::cargo::cargo_bin;
use predicates::prelude::*;

#[test]
fn test_repl_insert_and_select() {
    let mut cmd = Command::new(cargo_bin!());
    cmd.write_stdin(
        r#"insert 1 user1 person1@example.com
        select
        .exit"#,
    )
    .assert()
    .stdout(predicate::str::contains("db > Executed."))
    .stdout(predicate::str::contains(
        "db > (1, user1, person1@example.com)",
    ))
    .stdout(predicate::str::contains("db > Executed."));
}

#[test]
fn test_table_full() {
    let mut cmd = Command::new(cargo_bin!());
    let mut script = String::new();
    for i in 1..=1401 {
        script.push_str(&format!("insert {} user{} person{}@example.com\n", i, i, i))
    }
    script.push_str(".exit\n");
    let output = cmd.write_stdin(script).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    println!("{}", stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(lines.len() >= 2);
    assert_eq!(lines[lines.len() - 2], "db > Error: Table full.");
}

#[test]
fn test_insert_max_length_string() {
    let mut cmd = Command::new(cargo_bin!());
    let long_username = "a".repeat(32);
    let long_email = "a".repeat(255);
    let script = format!("insert 1 {} {}\nselect\n.exit\n", long_username, long_email);
    let output = cmd.write_stdin(script).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let selected_row = format!("db > (1, {}, {})", long_username, long_email);
    let expected = vec![
        "db > Executed.",
        selected_row.as_str(),
        "Executed.",
        "db > ",
    ];
    assert_eq!(lines, expected);
}

#[test]
fn test_insert_oversized_length_string() {
    let mut cmd = Command::new(cargo_bin!());
    let long_username = "a".repeat(33);
    let long_email = "a".repeat(256);
    let script = format!("insert 1 {} {}\nselect\n.exit\n", long_username, long_email);
    let output = cmd.write_stdin(script).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let expected = vec!["db > String is too long.", "db > Executed.", "db > "];
    assert_eq!(lines, expected);
}

#[test]
fn test_insert_negative_id() {
    let mut cmd = Command::new(cargo_bin!());
    let output = cmd
        .write_stdin("insert -1 test test@example.com\nselect\n.exit\n")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout.lines().collect();
    let expected = vec!["db > Invalid id number.", "db > Executed.", "db > "];
    assert_eq!(lines, expected);
}
