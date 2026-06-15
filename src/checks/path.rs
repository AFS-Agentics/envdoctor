//! PATH sanity checks — duplicates, missing entries, common dirs.

use crate::checks::{CheckResult, EnvDoctorResult};
use std::env;
use std::path::Path;

/// Check the PATH environment variable for common issues.
pub fn check() -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::new();

    results.push(check_path_defined());
    results.push(check_path_duplicates());
    results.push(check_path_missing_entries());
    results.push(check_common_dirs());

    Ok(results)
}

/// Verify that PATH is actually set.
fn check_path_defined() -> CheckResult {
    match env::var("PATH") {
        Ok(path) => {
            if path.is_empty() {
                CheckResult::fail(
                    "path",
                    "defined",
                    "PATH is set but empty".to_string(),
                    None,
                )
            } else {
                CheckResult::pass(
                    "path",
                    "defined",
                    format!("PATH is set ({} entries)", path.split(':').count()),
                )
            }
        }
        Err(_) => CheckResult::fail(
            "path",
            "defined",
            "PATH is not set at all".to_string(),
            None,
        ),
    }
}

/// Check for duplicate entries in PATH.
fn check_path_duplicates() -> CheckResult {
    let path = match env::var("PATH") {
        Ok(p) => p,
        Err(_) => {
            return CheckResult::fail(
                "path",
                "duplicates",
                "Cannot check duplicates — PATH not set".to_string(),
                None,
            )
        }
    };

    let entries: Vec<&str> = path.split(':').collect();
    let mut seen = std::collections::HashSet::new();
    let mut duplicates = Vec::new();

    for entry in &entries {
        if !entry.is_empty() && !seen.insert(entry) {
            duplicates.push(*entry);
        }
    }

    if duplicates.is_empty() {
        CheckResult::pass(
            "path",
            "duplicates",
            "No duplicate entries in PATH".to_string(),
        )
    } else {
        let detail = Some(format!(
            "Duplicate entries:\n  {}",
            duplicates.join("\n  ")
        ));
        CheckResult::warn(
            "path",
            "duplicates",
            format!("{} duplicate entr{} found", duplicates.len(), if duplicates.len() == 1 { "y" } else { "ies" }),
            detail,
        )
    }
}

/// Check that each entry in PATH actually exists on disk.
fn check_path_missing_entries() -> CheckResult {
    let path = match env::var("PATH") {
        Ok(p) => p,
        Err(_) => {
            return CheckResult::fail(
                "path",
                "entries_exist",
                "Cannot check entries — PATH not set".to_string(),
                None,
            )
        }
    };

    let mut missing = Vec::new();

    for entry in path.split(':') {
        if !entry.is_empty() && !Path::new(entry).exists() {
            missing.push(entry.to_string());
        }
    }

    if missing.is_empty() {
        CheckResult::pass(
            "path",
            "entries_exist",
            "All PATH entries exist on disk".to_string(),
        )
    } else {
        let detail = Some(format!(
            "Missing directories:\n  {}",
            missing.join("\n  ")
        ));
        CheckResult::warn(
            "path",
            "entries_exist",
            format!(
                "{} PATH entr{} do not exist on disk",
                missing.len(),
                if missing.len() == 1 { "y" } else { "ies" }
            ),
            detail,
        )
    }
}

/// Check for common directories that should be in PATH.
fn check_common_dirs() -> CheckResult {
    let path = match env::var("PATH") {
        Ok(p) => p,
        Err(_) => {
            return CheckResult::fail(
                "path",
                "common_dirs",
                "Cannot check common dirs — PATH not set".to_string(),
                None,
            )
        }
    };

    let home = env::var("HOME").unwrap_or_default();
    let common = vec![
        "/usr/local/bin",
        "/usr/bin",
        "/bin",
        "/usr/sbin",
        "/sbin",
    ];
    let cargo_bin = format!("{home}/.cargo/bin");
    let node_bin = format!("{home}/.npm-global/bin");
    let go_bin = format!("{home}/go/bin");

    let mut expected = common.clone();
    expected.push(&cargo_bin);
    expected.push(&node_bin);
    expected.push(&go_bin);

    let mut missing = Vec::new();

    for dir in &expected {
        if !path.split(':').any(|e| e == *dir) {
            missing.push(dir.to_string());
        }
    }

    if missing.is_empty() {
        CheckResult::pass(
            "path",
            "common_dirs",
            "All recommended directories are in PATH".to_string(),
        )
    } else {
        let detail = Some(format!(
            "Consider adding:\n  {}",
            missing.join("\n  ")
        ));
        CheckResult::warn(
            "path",
            "common_dirs",
            format!("{} recommended director{} not in PATH", missing.len(), if missing.len() == 1 { "y is" } else { "ies are" }),
            detail,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_returns_results() {
        let results = check().unwrap();
        assert_eq!(results.len(), 4);
    }

    #[test]
    fn test_path_defined_result() {
        let result = check_path_defined();
        // PATH is always set in a test environment
        assert_eq!(result.status.to_string(), "PASS");
    }

    #[test]
    fn test_path_duplicates_returns_result() {
        let result = check_path_duplicates();
        // We don't know if PATH has duplicates, but it should return a result
        assert!(result.status.to_string() == "PASS" || result.status.to_string() == "WARN");
    }

    #[test]
    fn test_missing_entries() {
        let result = check_path_missing_entries();
        // Should always return a status of PASS or WARN
        assert!(result.status.to_string() == "PASS" || result.status.to_string() == "WARN");
    }
}
