//! SSH key setup checks — files exist, permissions correct, agent running.

use crate::checks::{CheckResult, EnvDoctorResult};
use std::env;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

/// Common SSH key file names to check for.
const KEY_TYPES: &[&str] = &["id_ed25519", "id_rsa", "id_ecdsa", "id_dsa"];

/// Run all SSH checks.
pub fn check() -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::new();

    let home = env::var("HOME").unwrap_or_default();
    let ssh_dir = PathBuf::from(&home).join(".ssh");

    results.push(check_ssh_dir_exists(&ssh_dir));
    results.push(check_ssh_dir_permissions(&ssh_dir));
    results.push(check_ssh_keys_exist(&ssh_dir));
    results.push(check_ssh_agent());

    Ok(results)
}

/// Verify that ~/.ssh exists.
fn check_ssh_dir_exists(ssh_dir: &PathBuf) -> CheckResult {
    if ssh_dir.exists() {
        CheckResult::pass("ssh", "dir_exists", "~/.ssh directory exists".to_string())
    } else {
        CheckResult::fail(
            "ssh",
            "dir_exists",
            "~/.ssh directory does not exist".to_string(),
            Some("Run `mkdir -p ~/.ssh && chmod 700 ~/.ssh`".to_string()),
        )
    }
}

/// Verify ~/.ssh directory has correct permissions (700 or stricter).
fn check_ssh_dir_permissions(ssh_dir: &PathBuf) -> CheckResult {
    if !ssh_dir.exists() {
        return CheckResult::fail(
            "ssh",
            "dir_permissions",
            "Cannot check — ~/.ssh does not exist".to_string(),
            None,
        );
    }

    match fs::metadata(ssh_dir) {
        Ok(meta) => {
            let mode = meta.mode() & 0o777;
            // Correct: 700 (drwx------). Too permissive if group/other have any access.
            let is_restrictive = mode & 0o077 == 0;
            if is_restrictive {
                CheckResult::pass(
                    "ssh",
                    "dir_permissions",
                    format!("~/.ssh has correct permissions ({:03o})", mode),
                )
            } else {
                CheckResult::fail(
                    "ssh",
                    "dir_permissions",
                    format!(
                        "~/.ssh permissions are too permissive ({:03o}, should be 700)",
                        mode
                    ),
                    Some("Run `chmod 700 ~/.ssh`".to_string()),
                )
            }
        }
        Err(e) => CheckResult::fail(
            "ssh",
            "dir_permissions",
            format!("Cannot read ~/.ssh permissions: {e}"),
            None,
        ),
    }
}

/// Check for common SSH key files and their permissions.
fn check_ssh_keys_exist(ssh_dir: &PathBuf) -> CheckResult {
    if !ssh_dir.exists() {
        return CheckResult::fail(
            "ssh",
            "key_exists",
            "Cannot check — ~/.ssh does not exist".to_string(),
            None,
        );
    }

    let mut found_keys = Vec::new();
    let mut permission_issues = Vec::new();

    for key_name in KEY_TYPES {
        let key_path = ssh_dir.join(key_name);
        if key_path.exists() {
            found_keys.push(key_name.to_string());
            // Check private key permissions (should be 600)
            match fs::metadata(&key_path) {
                Ok(meta) => {
                    let mode = meta.mode() & 0o777;
                    if mode & 0o077 != 0 {
                        permission_issues.push(format!(
                            "{} has loose permissions ({:03o}, should be 600)",
                            key_name, mode
                        ));
                    }
                }
                Err(_) => {}
            }
        }
    }

    if found_keys.is_empty() {
        CheckResult::warn(
            "ssh",
            "key_exists",
            "No SSH private keys found in ~/.ssh".to_string(),
            Some("Run `ssh-keygen -t ed25519` to generate a key".to_string()),
        )
    } else {
        let message = format!(
            "Found SSH key{}: {}",
            if found_keys.len() == 1 { "" } else { "s" },
            found_keys.join(", ")
        );
        if permission_issues.is_empty() {
            CheckResult::pass("ssh", "key_exists", message)
        } else {
            CheckResult::warn(
                "ssh",
                "key_exists",
                message,
                Some(permission_issues.join("\n")),
            )
        }
    }
}

/// Check if ssh-agent is running.
fn check_ssh_agent() -> CheckResult {
    let socket = env::var("SSH_AUTH_SOCK");
    let pid = env::var("SSH_AGENT_PID");

    match (socket, pid) {
        (Ok(sock), Ok(_)) => {
            // Verify the socket actually exists
            if std::path::Path::new(&sock).exists() {
                CheckResult::pass(
                    "ssh",
                    "agent",
                    "ssh-agent is running".to_string(),
                )
            } else {
                CheckResult::warn(
                    "ssh",
                    "agent",
                    "SSH_AUTH_SOCK is set but socket file does not exist".to_string(),
                    Some(format!("Socket path: {sock}")),
                )
            }
        }
        (Ok(_), Err(_)) => {
            CheckResult::warn(
                "ssh",
                "agent",
                "SSH_AUTH_SOCK is set but SSH_AGENT_PID is not".to_string(),
                None,
            )
        }
        (Err(_), _) => CheckResult::warn(
            "ssh",
            "agent",
            "ssh-agent does not appear to be running".to_string(),
            Some("Run `eval \"$(ssh-agent -s)\"` to start it".to_string()),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::TempDir;

    #[test]
    fn test_check_returns_results() {
        let results = check().unwrap();
        assert_eq!(results.len(), 4);
    }

    #[test]
    fn test_ssh_dir_exists_missing() {
        let dir = PathBuf::from("/tmp/nonexistent_ssh_dir_xyz");
        let result = check_ssh_dir_exists(&dir);
        assert_eq!(result.status.to_string(), "FAIL");
    }

    #[test]
    fn test_ssh_dir_exists_present() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path().join(".ssh");
        fs::create_dir(&dir).unwrap();
        let result = check_ssh_dir_exists(&dir);
        assert_eq!(result.status.to_string(), "PASS");
    }

    #[test]
    fn test_ssh_dir_permissions_correct() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path().join(".ssh");
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        let result = check_ssh_dir_permissions(&dir);
        assert_eq!(result.status.to_string(), "PASS");
    }

    #[test]
    fn test_ssh_dir_permissions_wrong() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path().join(".ssh");
        fs::create_dir(&dir).unwrap();
        fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        let result = check_ssh_dir_permissions(&dir);
        assert_eq!(result.status.to_string(), "FAIL");
    }

    #[test]
    fn test_ssh_agent_result() {
        let result = check_ssh_agent();
        // Can be PASS, WARN, etc. — just ensure it doesn't panic
        assert!(!result.message.is_empty());
    }
}
