//! System health checks — disk space, memory, CPU.

use crate::checks::{CheckResult, EnvDoctorResult};
use std::env;
use std::path::Path;
use sysinfo::{Disks, System};

/// Run all system checks.
///
/// `verbose` controls whether detailed disk mount point information is shown.
pub fn check(verbose: bool) -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::new();

    let mut sys = System::new_all();

    results.push(check_home_disk_space(verbose));
    results.push(check_memory(&mut sys));
    results.push(check_cpu(&mut sys));

    Ok(results)
}

/// Check disk space for the home directory and common mount points.
fn check_home_disk_space(verbose: bool) -> CheckResult {
    let home = env::var("HOME").unwrap_or_else(|_| "/".to_string());
    let disks = Disks::new_with_refreshed_list();

    // Find the disk that contains the home directory
    let home_disk = disks.iter().find(|d| {
        let mount = d.mount_point().to_str().unwrap_or("");
        home.starts_with(mount)
    });

    let root_disk = disks.iter().find(|d| d.mount_point() == Path::new("/"));

    match home_disk {
        Some(disk) => {
            let available = disk.available_space();
            let total = disk.total_space();
            let used = total.saturating_sub(available);
            let pct_free = if total > 0 {
                (available as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            let mount = disk.mount_point().to_str().unwrap_or("(unknown)");

            let avail_gb = available as f64 / 1_073_741_824.0;
            let total_gb = total as f64 / 1_073_741_824.0;

            let message = format!(
                "{:.1} GB free of {:.1} GB on {} ({:.0}% free)",
                avail_gb, total_gb, mount, pct_free
            );

            let detail = if verbose {
                Some(format!(
                    "Mount point: {mount}\nTotal: {total_gb:.1} GB\nUsed: {:.1} GB\nAvailable: {avail_gb:.1} GB\nUsage: {:.0}%",
                    used as f64 / 1_073_741_824.0,
                    100.0 - pct_free
                ))
            } else {
                None
            };

            if pct_free < 5.0 {
                CheckResult::fail(
                    "system",
                    "disk_space",
                    format!("Critical disk space — {message}"),
                    detail,
                )
            } else if pct_free < 15.0 {
                CheckResult::warn(
                    "system",
                    "disk_space",
                    format!("Low disk space — {message}"),
                    detail,
                )
            } else {
                CheckResult::pass("system", "disk_space", message)
            }
        }
        None => {
            // Fallback: try root disk
            match root_disk {
                Some(disk) => {
                    let available = disk.available_space();
                    let total = disk.total_space();
                    let avail_gb = available as f64 / 1_073_741_824.0;
                    let total_gb = total as f64 / 1_073_741_824.0;
                    let pct_free = if total > 0 {
                        (available as f64 / total as f64) * 100.0
                    } else {
                        0.0
                    };
                    CheckResult::pass(
                        "system",
                        "disk_space",
                        format!("{:.1} GB free of {:.1} GB on / ({:.0}% free)", avail_gb, total_gb, pct_free),
                    )
                }
                None => CheckResult::warn(
                    "system",
                    "disk_space",
                    "Could not read disk information".to_string(),
                    None,
                ),
            }
        }
    }
}

/// Check memory usage.
fn check_memory(sys: &mut System) -> CheckResult {
    sys.refresh_memory();

    let total = sys.total_memory();
    let used = sys.used_memory();
    let available = sys.available_memory();

    let total_gb = total as f64 / 1_073_741_824.0;
    let used_gb = used as f64 / 1_073_741_824.0;
    let avail_gb = available as f64 / 1_073_741_824.0;
    let pct_used = if total > 0 {
        (used as f64 / total as f64) * 100.0
    } else {
        0.0
    };

    let message = format!(
        "{:.1} GB used / {:.1} GB total ({:.0}% used)",
        used_gb, total_gb, pct_used
    );

    if total == 0 {
        return CheckResult::warn(
            "system",
            "memory",
            "Could not read memory information".to_string(),
            None,
        );
    }

    if pct_used > 90.0 {
        CheckResult::warn(
            "system",
            "memory",
            format!("High memory usage — {message}"),
            Some(format!(
                "Total: {total_gb:.1} GB\nUsed: {used_gb:.1} GB\nAvailable: {avail_gb:.1} GB"
            )),
        )
    } else {
        CheckResult::pass("system", "memory", message)
    }
}

/// Check CPU information.
fn check_cpu(sys: &mut System) -> CheckResult {
    sys.refresh_cpu_usage();

    let cpu_count = sys.physical_core_count().unwrap_or(0);
    let logical_count = sys.cpus().len();

    // Get a quick CPU usage sample
    std::thread::sleep(std::time::Duration::from_millis(100));
    sys.refresh_cpu_usage();

    let global_cpu = sys.global_cpu_info();
    let cpu_usage = global_cpu.cpu_usage();

    let detail = Some(format!(
        "Physical cores: {cpu_count}\nLogical CPUs: {logical_count}\nCurrent usage: {cpu_usage:.1}%"
    ));

    // Normalize CPU name
    let brand = global_cpu.brand().trim();

    let message = if brand.is_empty() {
        format!("{logical_count} CPU{} detected ({cpu_count} physical cores)", if logical_count == 1 { "" } else { "s" })
    } else {
        format!("{brand} — {logical_count} logical CPU{}", if logical_count == 1 { "" } else { "s" })
    };

    if cpu_usage > 90.0 {
        CheckResult::warn(
            "system",
            "cpu",
            format!("High CPU usage ({cpu_usage:.1}%)"),
            detail,
        )
    } else {
        CheckResult::pass("system", "cpu", message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_returns_all() {
        let results = check(true).unwrap();
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn test_check_has_correct_categories() {
        let results = check(false).unwrap();
        for r in &results {
            assert_eq!(r.category, "system");
        }
    }

    #[test]
    fn test_check_verbose_vs_nonverbose() {
        let non_verbose = check(false).unwrap();
        let verbose = check(true).unwrap();
        // Both should have the same number of results
        assert_eq!(non_verbose.len(), verbose.len());
    }
}
