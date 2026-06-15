//! DNS resolution checks for common domains.

use crate::checks::{CheckResult, EnvDoctorResult};
use std::net::ToSocketAddrs;

/// Domains to check for DNS resolution.
const DOMAINS: &[&str] = &[
    "google.com",
    "github.com",
    "crates.io",
    "registry.npmjs.org",
    "pypi.org",
];

/// Run all DNS checks.
pub fn check() -> EnvDoctorResult<Vec<CheckResult>> {
    let mut results = Vec::with_capacity(DOMAINS.len());

    for domain in DOMAINS {
        results.push(resolve_domain(domain));
    }

    Ok(results)
}

/// Attempt to resolve a domain name.
fn resolve_domain(domain: &str) -> CheckResult {
    // ToSocketAddrs requires a port even though we don't need one for resolution
    let addr = format!("{domain}:80");

    match addr.to_socket_addrs() {
        Ok(addrs) => {
            let resolved: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
            if resolved.is_empty() {
                CheckResult::fail(
                    "dns",
                    domain,
                    format!("{domain} — resolved but no addresses returned"),
                    None,
                )
            } else {
                CheckResult::pass(
                    "dns",
                    domain,
                    format!("{domain} — resolves to {}", resolved.join(", ")),
                )
            }
        }
        Err(e) => {
            CheckResult::fail(
                "dns",
                domain,
                format!("{domain} — resolution failed: {e}"),
                Some(format!(
                    "Could not resolve {domain}. Check your DNS settings / network connection."
                )),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_returns_all_domains() {
        let results = check().unwrap();
        assert_eq!(results.len(), DOMAINS.len());
    }

    #[test]
    fn test_resolve_known_domain() {
        // google.com should resolve on any internet-connected machine
        let result = resolve_domain("google.com");
        assert_eq!(result.status.to_string(), "PASS");
        assert!(result.message.starts_with("google.com"));
    }

    #[test]
    fn test_resolve_domain_has_category() {
        let result = resolve_domain("github.com");
        assert_eq!(result.category, "dns");
    }
}
