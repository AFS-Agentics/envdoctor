//! Docker daemon health checks.

use crate::checks::{CheckResult, EnvDoctorResult};
use std::process::Command;

/// Run all Docker checks.
pub fn check() -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::new();

    results.push(check_docker_installed());
    // Only check daemon health if docker CLI is available
    if results.last().map_or(false, |r| r.status.to_string() == "PASS") {
        results.push(check_docker_daemon());
    }

    Ok(results)
}

/// Check if docker CLI is installed.
fn check_docker_installed() -> CheckResult {
    match Command::new("docker").arg("--version").output() {
        Ok(output) => {
            if output.status.success() {
                let version = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let version = if version.is_empty() {
                    String::from_utf8_lossy(&output.stderr).trim().to_string()
                } else {
                    version
                };
                CheckResult::pass(
                    "docker",
                    "cli",
                    format!("Docker CLI available — {version}"),
                )
            } else {
                CheckResult::pass("docker", "cli", "Docker CLI available".to_string())
            }
        }
        Err(e) => CheckResult::warn(
            "docker",
            "cli",
            "Docker CLI not installed".to_string(),
            Some(format!("{e}. Install Docker from https://docs.docker.com/get-docker/")),
        ),
    }
}

/// Check if docker daemon is running and responsive.
fn check_docker_daemon() -> CheckResult {
    match Command::new("docker").args(["info", "--format", "{{.ServerVersion}}"]).output() {
        Ok(output) => {
            if output.status.success() {
                let version = String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if version.is_empty() {
                    CheckResult::pass(
                        "docker",
                        "daemon",
                        "Docker daemon is running".to_string(),
                    )
                } else {
                    CheckResult::pass(
                        "docker",
                        "daemon",
                        format!("Docker daemon is running (v{version})"),
                    )
                }
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                if stderr.contains("Cannot connect") || stderr.contains("Is the docker daemon running") {
                    CheckResult::fail(
                        "docker",
                        "daemon",
                        "Docker daemon is not running".to_string(),
                        Some("Run `docker info` for details, or start Docker Desktop / dockerd.".to_string()),
                    )
                } else {
                    CheckResult::fail(
                        "docker",
                        "daemon",
                        "Docker daemon returned an error".to_string(),
                        Some(stderr),
                    )
                }
            }
        }
        Err(e) => CheckResult::fail(
            "docker",
            "daemon",
            "Could not query Docker daemon".to_string(),
            Some(format!("{e}")),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_returns_results() {
        let results = check().unwrap();
        assert!(!results.is_empty());
        assert!(results.len() <= 2);
    }

    #[test]
    fn test_docker_installed_result() {
        let result = check_docker_installed();
        // Should not panic, returns either PASS or WARN
        assert!(
            result.status.to_string() == "PASS" || result.status.to_string() == "WARN",
            "Unexpected status: {}",
            result.status
        );
    }
}
