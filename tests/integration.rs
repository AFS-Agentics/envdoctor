//! Integration tests for envdoctor.
//!
//! These tests run the actual binary or exercise the public API
//! end-to-end.

use std::process::Command;

/// Path to the built binary (set by cargo test working directory).
const BINARY: &str = env!("CARGO_BIN_EXE_envdoctor");

#[test]
fn test_help_flag() {
    let output = Command::new(BINARY)
        .arg("--help")
        .output()
        .expect("Failed to run envdoctor --help");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("envdoctor"));
    assert!(stdout.contains("check"));
    assert!(stdout.contains("list"));
    assert!(stdout.contains("json"));
}

#[test]
fn test_version_flag() {
    let output = Command::new(BINARY)
        .arg("--version")
        .output()
        .expect("Failed to run envdoctor --version");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("0.1.0"));
}

#[test]
fn test_list_command() {
    let output = Command::new(BINARY)
        .arg("list")
        .output()
        .expect("Failed to run envdoctor list");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("tools"));
    assert!(stdout.contains("path"));
    assert!(stdout.contains("ssh"));
    assert!(stdout.contains("docker"));
    assert!(stdout.contains("dns"));
    assert!(stdout.contains("env_vars"));
    assert!(stdout.contains("system"));
}

#[test]
fn test_check_command_runs() {
    let output = Command::new(BINARY)
        .arg("check")
        .output()
        .expect("Failed to run envdoctor check");
    // Should succeed or warn, but not crash
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("PASS") || stdout.contains("WARN") || stdout.contains("FAIL"));
    assert!(stdout.contains("Environment Health Report"));
}

#[test]
fn test_check_specific_category() {
    let output = Command::new(BINARY)
        .args(["check", "tools"])
        .output()
        .expect("Failed to run envdoctor check tools");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // tools checks should show tool names
    assert!(stdout.contains("git") || stdout.contains("node") || stdout.contains("rustc"));
}

#[test]
fn test_check_path_category() {
    let output = Command::new(BINARY)
        .args(["check", "path"])
        .output()
        .expect("Failed to run envdoctor check path");
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should produce output with check results
    assert!(!stdout.is_empty());
    // Category should appear in output
    assert!(stdout.contains("path"));
}

#[test]
fn test_json_command() {
    let output = Command::new(BINARY)
        .arg("json")
        .output()
        .expect("Failed to run envdoctor json");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with('{') || stdout.contains("\"results\""));
    assert!(stdout.contains("\"summary\""));
}

#[test]
fn test_silent_mode() {
    let output = Command::new(BINARY)
        .args(["--silent", "check"])
        .output()
        .expect("Failed to run envdoctor --silent check");
    // Should produce no stdout
    assert!(output.stdout.is_empty());
}

#[test]
fn test_check_unknown_category() {
    let output = Command::new(BINARY)
        .args(["check", "nonexistent_category_xyz"])
        .output()
        .expect("Failed to run envdoctor check with unknown category");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown category"));
}

#[test]
fn test_verbose_flag_shows_detail() {
    let output = Command::new(BINARY)
        .args(["--verbose", "check"])
        .output()
        .expect("Failed to run envdoctor --verbose check");
    // Verbose mode should not crash — exit code may be non-zero if some
    // checks fail (e.g. Docker not running), but it should produce output
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty(), "verbose mode should produce output");
    assert!(
        stdout.contains("PASS") || stdout.contains("WARN") || stdout.contains("FAIL"),
        "expected PASS/WARN/FAIL in output"
    );
}
