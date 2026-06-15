//! Check for installed development tools and their versions.

use crate::checks::{CheckResult, EnvDoctorResult};
use std::process::Command;

/// Tools to check for, along with the version flag used to query them.
const TOOLS: &[(&str, &str)] = &[
    ("git", "--version"),
    ("docker", "--version"),
    ("node", "--version"),
    ("python3", "--version"),
    ("rustc", "--version"),
    ("go", "version"),
    ("npm", "--version"),
    ("cargo", "--version"),
    ("gh", "--version"),
];

/// Run all tool checks and return the results.
pub fn check() -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::with_capacity(TOOLS.len());

    for (tool, flag) in TOOLS {
        let result = check_tool(tool, flag);
        results.push(result);
    }

    Ok(results)
}

/// Check whether a single tool is installed and retrieve its version string.
fn check_tool(name: &str, version_flag: &str) -> CheckResult {
    match Command::new(name).arg(version_flag).output() {
        Ok(output) => {
            if output.status.success() {
                let version = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let version = if version.is_empty() {
                    String::from_utf8_lossy(&output.stderr)
                        .lines()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string()
                } else {
                    version
                };
                if version.is_empty() {
                    CheckResult::pass("tools", name, format!("{} — found (version unknown)", name))
                } else {
                    CheckResult::pass(
                        "tools",
                        name,
                        format!("{} — found {version}", name),
                    )
                }
            } else {
                CheckResult::fail(
                    "tools",
                    name,
                    format!("{} — binary exists but returned error", name),
                    None,
                )
            }
        }
        Err(e) => {
            // Binary not found or couldn't be executed
            CheckResult::fail(
                "tools",
                name,
                format!("{} — not found", name),
                Some(format!("{e}")),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_tools_returns_something() {
        let results = check().unwrap();
        assert!(!results.is_empty());
        // At minimum, the tool that's running this check should be present
        let cargo = results.iter().find(|r| r.name == "cargo");
        assert!(cargo.is_some());
    }

    #[test]
    fn test_check_tool_found() {
        // cargo should always be available in a Rust project
        let result = check_tool("cargo", "--version");
        assert_eq!(result.status.to_string(), "PASS");
        assert!(result.message.contains("cargo"));
    }

    #[test]
    fn test_check_tool_not_found() {
        let result = check_tool("nonexistent_tool_xyz", "--version");
        assert_eq!(result.status.to_string(), "FAIL");
        assert!(result.message.contains("not found"));
    }

    #[test]
    fn test_all_tools_tested() {
        // Verify we have the expected number of tools
        assert_eq!(TOOLS.len(), 9);
    }
}
