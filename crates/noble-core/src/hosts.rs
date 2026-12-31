use crate::{CoreError, Result};

/// Checks and normalises a domain that should be blocked.
pub fn validate_domain(input: &str) -> Result<String> {
    Err(CoreError::Invalid(input.to_owned()))
}

/// Returns the hosts file with the managed section set to `domains`.
pub fn apply_block(current: &str, _domains: &[String]) -> String {
    current.to_owned()
}

/// Domains inside the managed section.
pub fn blocked_domains(_current: &str) -> Vec<String> {
    Vec::new()
}
