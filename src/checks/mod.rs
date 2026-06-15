//! Environment check modules.
//!
//! Each submodule implements a category of environment diagnostics.
//! The main entry point is [`run_all_checks`] which aggregates results
//! from every category.

pub mod docker;
pub mod dns;
pub mod env_vars;
pub mod path;
pub mod ssh;
pub mod system;
pub mod tools;

use serde::Serialize;
use std::fmt;

/// The status of a single check item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum CheckStatus {
    /// Everything is fine.
    Pass,
    /// Something is sub‑optimal but not broken.
    Warn,
    /// An important check failed.
    Fail,
    /// Informational – neither pass nor fail.
    Info,
}

impl CheckStatus {
    /// Human‑readable label used in terminal output.
    pub fn label(&self) -> &'static str {
        match self {
            CheckStatus::Pass => "PASS",
            CheckStatus::Warn => "WARN",
            CheckStatus::Fail => "FAIL",
            CheckStatus::Info => "INFO",
        }
    }

    /// Numeric exit code contribution (0 for pass/info, 1 for warn, 2 for fail).
    pub fn exit_code(&self) -> i32 {
        match self {
            CheckStatus::Pass | CheckStatus::Info => 0,
            CheckStatus::Warn => 1,
            CheckStatus::Fail => 2,
        }
    }
}

impl fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label())
    }
}

/// A single diagnostic result produced by a check.
#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    /// Category this result belongs to (e.g. "tools", "path", "ssh").
    pub category: String,
    /// Short name for the specific check (e.g. "git", "docker").
    pub name: String,
    /// Outcome status.
    pub status: CheckStatus,
    /// One‑line human‑readable summary.
    pub message: String,
    /// Optional longer explanation (shown in verbose mode).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl CheckResult {
    /// Create a new check result.
    pub fn new(
        category: &str,
        name: &str,
        status: CheckStatus,
        message: String,
        detail: Option<String>,
    ) -> Self {
        Self {
            category: category.to_string(),
            name: name.to_string(),
            status,
            message,
            detail,
        }
    }

    /// Convenience constructor for a passing result.
    pub fn pass(category: &str, name: &str, message: String) -> Self {
        Self::new(category, name, CheckStatus::Pass, message, None)
    }

    /// Convenience constructor for a warning result.
    pub fn warn(category: &str, name: &str, message: String, detail: Option<String>) -> Self {
        Self::new(category, name, CheckStatus::Warn, message, detail)
    }

    /// Convenience constructor for a failing result.
    pub fn fail(category: &str, name: &str, message: String, detail: Option<String>) -> Self {
        Self::new(category, name, CheckStatus::Fail, message, detail)
    }

    /// Convenience constructor for an informational result.
    pub fn info(category: &str, name: &str, message: String) -> Self {
        Self::new(category, name, CheckStatus::Info, message, None)
    }
}

/// A generic error type used throughout the check modules.
pub type EnvDoctorError = Box<dyn std::error::Error + Send + Sync>;

/// A result type alias for convenience.
pub type EnvDoctorResult<T> = Result<T, EnvDoctorError>;

/// Category descriptor returned by [`list_categories`].
#[derive(Debug, Clone, Serialize)]
pub struct CategoryInfo {
    /// Machine‑readable category name (also used as subcommand argument).
    pub name: String,
    /// Short description of what this category checks.
    pub description: String,
}

/// All available check categories.
pub fn list_categories() -> Vec<CategoryInfo> {
    vec![
        CategoryInfo {
            name: "tools".to_string(),
            description: "Installed development tools with version detection".to_string(),
        },
        CategoryInfo {
            name: "path".to_string(),
            description: "PATH sanity check (duplicates, missing entries)".to_string(),
        },
        CategoryInfo {
            name: "ssh".to_string(),
            description: "SSH key setup and agent status".to_string(),
        },
        CategoryInfo {
            name: "docker".to_string(),
            description: "Docker daemon health".to_string(),
        },
        CategoryInfo {
            name: "dns".to_string(),
            description: "DNS resolution for common domains".to_string(),
        },
        CategoryInfo {
            name: "env_vars".to_string(),
            description: "Common environment variable presence".to_string(),
        },
        CategoryInfo {
            name: "system".to_string(),
            description: "Disk space, memory, and CPU info".to_string(),
        },
    ]
}

/// Run every available check and collect all results.
pub fn run_all_checks(verbose: bool) -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::new();

    results.extend(tools::check()?);
    results.extend(path::check()?);
    results.extend(ssh::check()?);
    results.extend(docker::check()?);
    results.extend(dns::check()?);
    results.extend(env_vars::check()?);
    results.extend(system::check(verbose)?);

    Ok(results)
}

/// Run only the checks belonging to a named category.
///
/// Returns an error if the category is unknown.
pub fn run_category_checks(category: &str, verbose: bool) -> EnvDoctorResult<Vec<CheckResult>> {
    match category {
        "tools" => tools::check(),
        "path" => path::check(),
        "ssh" => ssh::check(),
        "docker" => docker::check(),
        "dns" => dns::check(),
        "env_vars" => env_vars::check(),
        "system" => system::check(verbose),
        _ => Err(format!("unknown category: {category}. Use `envdoctor list` to see available categories.").into()),
    }
}
