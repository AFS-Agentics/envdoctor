//! CLI argument parsing using clap.

use clap::{Parser, Subcommand};

/// Cross-platform CLI environment diagnostics tool.
///
/// Scans the user's development environment and produces a colour-coded
/// health report covering installed tools, PATH sanity, SSH setup, Docker
/// daemon health, DNS resolution, environment variables, and system
/// resources (disk, memory, CPU).
#[derive(Parser, Debug)]
#[command(
    name = "envdoctor",
    version = "0.1.0",
    about = "Cross-platform CLI environment diagnostics tool",
    long_about = None,
    propagate_version = true,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    /// Enable verbose output with detailed information.
    #[arg(long, global = true, short = 'v')]
    pub verbose: bool,

    /// Silent mode — only output the exit code (no stdout).
    #[arg(long, global = true, short = 's')]
    pub silent: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Run environment checks (all categories, or a specific one).
    Check {
        /// Optional category to check (e.g., "tools", "path", "ssh").
        /// Run `envdoctor list` to see all available categories.
        #[arg(value_name = "CATEGORY")]
        category: Option<String>,
    },

    /// List available check categories.
    List,

    /// Output all check results as JSON (useful for CI pipelines).
    Json,
}

impl Cli {
    /// Parse CLI arguments from the environment.
    pub fn parse_args() -> Self {
        Self::parse()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn test_cli_command_factory() {
        // Verify the CLI definition is valid
        Cli::command().debug_assert();
    }

    #[test]
    fn test_parse_check() {
        let cli = Cli::parse_from(["envdoctor", "check"]);
        assert!(matches!(cli.command, Command::Check { category: None }));
        assert!(!cli.verbose);
        assert!(!cli.silent);
    }

    #[test]
    fn test_parse_check_with_category() {
        let cli = Cli::parse_from(["envdoctor", "check", "tools"]);
        match cli.command {
            Command::Check { category } => {
                assert_eq!(category, Some("tools".to_string()));
            }
            _ => panic!("expected Check command"),
        }
    }

    #[test]
    fn test_parse_list() {
        let cli = Cli::parse_from(["envdoctor", "list"]);
        assert!(matches!(cli.command, Command::List));
    }

    #[test]
    fn test_parse_json() {
        let cli = Cli::parse_from(["envdoctor", "json"]);
        assert!(matches!(cli.command, Command::Json));
    }

    #[test]
    fn test_parse_verbose_flag() {
        let cli = Cli::parse_from(["envdoctor", "--verbose", "list"]);
        assert!(cli.verbose);
    }

    #[test]
    fn test_parse_silent_flag() {
        let cli = Cli::parse_from(["envdoctor", "--silent", "json"]);
        assert!(cli.silent);
    }

    #[test]
    fn test_parse_short_flags() {
        let cli = Cli::parse_from(["envdoctor", "-v", "-s", "check", "path"]);
        assert!(cli.verbose);
        assert!(cli.silent);
        match cli.command {
            Command::Check { category } => {
                assert_eq!(category, Some("path".to_string()));
            }
            _ => panic!("expected Check command"),
        }
    }
}
