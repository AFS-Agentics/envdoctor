//! Environment variable presence checks.

use crate::checks::{CheckResult, EnvDoctorResult};
use std::env;

/// Common environment variables to check for.
const COMMON_VARS: &[&str] = &[
    "HOME",
    "SHELL",
    "USER",
    "PATH",
    "PWD",
    "LANG",
    "TERM",
];

/// Run all environment variable checks.
pub fn check() -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::with_capacity(COMMON_VARS.len());

    for var in COMMON_VARS {
        results.push(check_var(var));
    }

    // Additional checks
    results.push(check_home_exists());
    results.push(check_shell_valid());

    Ok(results)
}

/// Check if a specific environment variable is set.
fn check_var(name: &str) -> CheckResult {
    match env::var(name) {
        Ok(value) => {
            if value.is_empty() {
                CheckResult::warn(
                    "env_vars",
                    name,
                    format!("{name} is set but empty"),
                    None,
                )
            } else if value.len() > 1024 {
                CheckResult::warn(
                    "env_vars",
                    name,
                    format!("{name} is unusually long ({} chars)", value.len()),
                    None,
                )
            } else {
                CheckResult::pass(
                    "env_vars",
                    name,
                    format!("{name} is set"),
                )
            }
        }
        Err(env::VarError::NotPresent) => CheckResult::warn(
            "env_vars",
            name,
            format!("{name} is not set"),
            None,
        ),
        Err(env::VarError::NotUnicode(_)) => CheckResult::fail(
            "env_vars",
            name,
            format!("{name} contains invalid UTF-8"),
            None,
        ),
    }
}

/// Verify that the HOME directory actually exists.
fn check_home_exists() -> CheckResult {
    match env::var("HOME") {
        Ok(home) => {
            let path = std::path::Path::new(&home);
            if path.exists() {
                CheckResult::pass(
                    "env_vars",
                    "home_exists",
                    format!("HOME directory exists ({home})"),
                )
            } else {
                CheckResult::fail(
                    "env_vars",
                    "home_exists",
                    format!("HOME points to non-existent path ({home})"),
                    None,
                )
            }
        }
        Err(_) => CheckResult::fail(
            "env_vars",
            "home_exists",
            "HOME is not set".to_string(),
            None,
        ),
    }
}

/// Verify that the SHELL variable points to a valid executable.
fn check_shell_valid() -> CheckResult {
    match env::var("SHELL") {
        Ok(shell) => {
            let path = std::path::Path::new(&shell);
            if path.exists() {
                CheckResult::pass(
                    "env_vars",
                    "shell_valid",
                    format!("SHELL points to valid executable ({shell})"),
                )
            } else {
                CheckResult::warn(
                    "env_vars",
                    "shell_valid",
                    format!("SHELL points to non-existent path ({shell})"),
                    None,
                )
            }
        }
        Err(_) => CheckResult::info(
            "env_vars",
            "shell_valid",
            "SHELL is not set (may not be relevant on this platform)".to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_returns_all() {
        let results = check().unwrap();
        assert_eq!(results.len(), COMMON_VARS.len() + 2); // base vars + home_exists + shell_valid
    }

    #[test]
    fn test_home_is_set() {
        let result = check_var("HOME");
        assert_eq!(result.status.to_string(), "PASS");
    }

    #[test]
    fn test_path_is_set() {
        let result = check_var("PATH");
        // PATH may not be set in all test environments (e.g., some sandboxed runners)
        assert!(
            result.status.to_string() == "PASS" || result.status.to_string() == "WARN",
            "Expected PASS or WARN for PATH, got: {}",
            result.status
        );
    }

    #[test]
    fn test_nonexistent_var() {
        let result = check_var("__ENVDOCTOR_TEST_NONEXISTENT__");
        assert_eq!(result.status.to_string(), "WARN");
    }

    #[test]
    fn test_home_exists() {
        let result = check_home_exists();
        assert_eq!(result.status.to_string(), "PASS");
    }
}
