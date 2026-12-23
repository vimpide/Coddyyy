use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn coddyy() -> Command {
    Command::new(env!("CARGO_BIN_EXE_coddyy"))
}

fn test_directory(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "coddyy-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(&directory).unwrap();
    directory
}

#[test]
fn no_command_prints_help() {
    let output = coddyy().output().unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout)
        .contains("A free, local CLI coding assistant."));
}

#[test]
fn edit_replaces_single_occurrence() {
    let directory = test_directory("edit-success");
    let path = directory.join("example.txt");
    fs::write(&path, "before old after").unwrap();
    let output = coddyy()
        .arg("edit")
        .arg(&path)
        .args(["--find", "old", "--replace", "new"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "before new after"
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn edit_rejects_multiple_occurrences() {
    let directory = test_directory("edit-multiple");
    let path = directory.join("example.txt");
    fs::write(&path, "old old").unwrap();
    let output = coddyy()
        .arg("edit")
        .arg(&path)
        .args(["--find", "old", "--replace", "new"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(fs::read_to_string(&path).unwrap(), "old old");
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn run_returns_command_exit_code() {
    let output = coddyy()
        .args(["run", "--", "sh", "-c", "exit 3"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
}

#[test]
fn run_requires_command() {
    let output = coddyy().arg("run").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}
