//! envdoctor — Cross-platform CLI environment diagnostics tool.
//!
//! Scans the user's development environment and produces a colour-coded
//! health report covering installed tools, PATH sanity, SSH setup, Docker
//! daemon health, DNS resolution, environment variables, and system
//! resources (disk, memory, CPU).

mod checks;
mod cli;
mod reporter;

use checks::{list_categories, run_all_checks, run_category_checks};
use cli::{Cli, Command};
use reporter::{print_categories, print_json, print_report, Report};
use std::io;

fn main() {
    let cli = Cli::parse_args();

    // Determine output destination based on --silent
    let silent = cli.silent;

    let result = match &cli.command {
        Command::Check { category } => match category {
            Some(cat) => run_category_checks(cat, cli.verbose),
            None => run_all_checks(cli.verbose),
        },
        Command::List => {
            let cats = list_categories();
            if !silent {
                if let Err(e) = print_categories(&cats) {
                    eprintln!("Error printing categories: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        Command::Json => {
            let results = match run_all_checks(cli.verbose) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Error running checks: {e}");
                    std::process::exit(1);
                }
            };
            let report = Report::new(results);
            if !silent {
                let stdout = io::stdout();
                let handle = stdout.lock();
                if let Err(e) = print_json(&report, handle) {
                    eprintln!("Error writing JSON: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
    };

    let results = match result {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    let report = Report::new(results);
    let exit_code = report.exit_code();

    if !silent {
        if let Err(e) = print_report(&report, cli.verbose) {
            eprintln!("Error printing report: {e}");
            std::process::exit(1);
        }
    }

    std::process::exit(exit_code);
}
