//! Terminal output formatting and report generation.
//!
//! Supports colourised terminal output, JSON output for CI, and
//! silent (exit-code-only) mode.

use crate::checks::{CheckResult, CheckStatus, CategoryInfo};
use colored::*;
use serde::Serialize;
use std::io::{self, Write};

/// Complete report emitted at the end of a check run.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// Individual check results.
    pub results: Vec<CheckResult>,
    /// Summary counts.
    pub summary: ReportSummary,
}

/// Summary statistics for a check run.
#[derive(Debug, Clone, Serialize)]
pub struct ReportSummary {
    pub total: usize,
    pub passed: usize,
    pub warnings: usize,
    pub failures: usize,
    pub info: usize,
}

impl Report {
    /// Build a report from a vector of check results.
    pub fn new(results: Vec<CheckResult>) -> Self {
        let passed = results.iter().filter(|r| r.status == CheckStatus::Pass).count();
        let warnings = results.iter().filter(|r| r.status == CheckStatus::Warn).count();
        let failures = results.iter().filter(|r| r.status == CheckStatus::Fail).count();
        let info = results.iter().filter(|r| r.status == CheckStatus::Info).count();

        let summary = ReportSummary {
            total: results.len(),
            passed,
            warnings,
            failures,
            info,
        };

        Report { results, summary }
    }

    /// Determine the overall exit code from the report.
    pub fn exit_code(&self) -> i32 {
        self.results
            .iter()
            .map(|r| r.status.exit_code())
            .max()
            .unwrap_or(0)
    }
}

/// Print results to stdout with colours and emoji.
pub fn print_report(report: &Report, verbose: bool) -> io::Result<()> {
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    writeln!(handle, "\n{}", "Environment Health Report".bold().underline())?;
    writeln!(
        handle,
        "{}",
        "─".repeat(60).dimmed()
    )?;

    for result in &report.results {
        let emoji = match result.status {
            CheckStatus::Pass => "✅",
            CheckStatus::Warn => "⚠️ ",
            CheckStatus::Fail => "❌",
            CheckStatus::Info => "ℹ️ ",
        };

        let status_colored = match result.status {
            CheckStatus::Pass => format!("[{}]", result.status.label()).green().bold(),
            CheckStatus::Warn => format!("[{}]", result.status.label()).yellow().bold(),
            CheckStatus::Fail => format!("[{}]", result.status.label()).red().bold(),
            CheckStatus::Info => format!("[{}]", result.status.label()).cyan().bold(),
        };

        let category_colored = result.category.cyan();
        let name_colored = result.name.white();

        writeln!(
            handle,
            "{} {} {} / {} — {}",
            emoji,
            status_colored,
            category_colored,
            name_colored,
            result.message
        )?;

        if verbose {
            if let Some(ref detail) = result.detail {
                for line in detail.lines() {
                    writeln!(handle, "   {} {}", "│".dimmed(), line.dimmed())?;
                }
            }
        }
    }

    // Print summary
    writeln!(handle, "{}", "─".repeat(60).dimmed())?;
    let summary = &report.summary;
    write!(
        handle,
        "{} {} | {} {} | {} {} | {} {}",
        "Summary:".bold(),
        summary.total,
        summary.passed.to_string().green().bold(),
        "passed",
        summary.warnings.to_string().yellow().bold(),
        "warnings",
        summary.failures.to_string().red().bold(),
        "failures",
    )?;
    if summary.info > 0 {
        write!(handle, " | {} {}", summary.info.to_string().cyan(), "info")?;
    }
    writeln!(handle)?;
    writeln!(handle)?;

    Ok(())
}

/// Print results as JSON.
pub fn print_json(report: &Report, writer: impl Write) -> serde_json::Result<()> {
    serde_json::to_writer_pretty(writer, report)?;
    Ok(())
}

/// Print the list of available check categories.
pub fn print_categories(categories: &[CategoryInfo]) -> io::Result<()> {
    let stdout = io::stdout();
    let mut handle = stdout.lock();

    writeln!(handle, "\n{}", "Available check categories:".bold().underline())?;
    writeln!(handle, "{}", "─".repeat(40).dimmed())?;

    for cat in categories {
        writeln!(
            handle,
            "  {} — {}",
            cat.name.green().bold(),
            cat.description
        )?;
    }

    writeln!(
        handle,
        "\nUse: {} <category>",
        "envdoctor check".cyan()
    )?;
    writeln!(handle)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::CheckResult;

    fn make_results() -> Vec<CheckResult> {
        vec![
            CheckResult::pass("tools", "git", "git found".to_string()),
            CheckResult::warn("path", "duplicates", "duplicate entries".to_string(), None),
            CheckResult::fail("docker", "daemon", "not running".to_string(), None),
            CheckResult::info("env_vars", "shell_valid", "SHELL not set".to_string()),
        ]
    }

    #[test]
    fn test_report_counts() {
        let report = Report::new(make_results());
        assert_eq!(report.summary.total, 4);
        assert_eq!(report.summary.passed, 1);
        assert_eq!(report.summary.warnings, 1);
        assert_eq!(report.summary.failures, 1);
        assert_eq!(report.summary.info, 1);
    }

    #[test]
    fn test_exit_code_no_failures() {
        let results = vec![
            CheckResult::pass("tools", "git", "ok".to_string()),
            CheckResult::warn("path", "dupes", "warn".to_string(), None),
        ];
        let report = Report::new(results);
        assert_eq!(report.exit_code(), 1); // warn = 1
    }

    #[test]
    fn test_exit_code_with_failure() {
        let results = vec![
            CheckResult::pass("tools", "git", "ok".to_string()),
            CheckResult::fail("docker", "daemon", "fail".to_string(), None),
        ];
        let report = Report::new(results);
        assert_eq!(report.exit_code(), 2); // fail = 2
    }

    #[test]
    fn test_exit_code_all_pass() {
        let results = vec![
            CheckResult::pass("tools", "git", "ok".to_string()),
            CheckResult::pass("path", "defined", "ok".to_string()),
        ];
        let report = Report::new(results);
        assert_eq!(report.exit_code(), 0);
    }

    #[test]
    fn test_json_serialization() {
        let report = Report::new(make_results());
        let json = serde_json::to_string(&report).unwrap();
        assert!(json.contains("git"));
        assert!(json.contains("Pass"));
        assert!(json.contains("summary"));
    }
}
