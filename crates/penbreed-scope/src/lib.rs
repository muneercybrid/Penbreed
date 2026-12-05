//! Penbreed Scope Engine.

use regex::Regex;
use std::net::IpAddr;
use std::str::FromStr;

pub fn validate_target(target: &str) -> Result<(), String> {
    if target.is_empty() || target.len() > 255 {
        return Err("Target length must be between 1 and 255 characters".into());
    }
    let invalid_chars = [';', '|', '&', '$', '`', '>', '<', '(', ')', '\n', '\r'];
    if target.contains(|c| invalid_chars.contains(&c)) {
        return Err("Target contains invalid characters".into());
    }
    if IpAddr::from_str(target).is_ok() { return Ok(()); }
    let domain_regex = Regex::new(r"^([a-zA-Z0-9-]+\.)+[a-zA-Z]{2,}$").unwrap();
    if domain_regex.is_match(target) { return Ok(()); }
    Err("Target is neither a valid IP address nor a valid domain name".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ipv4()   { assert!(validate_target("127.0.0.1").is_ok()); }
    #[test] fn ipv6()   { assert!(validate_target("::1").is_ok()); }
    #[test] fn domain() { assert!(validate_target("example.com").is_ok()); }
    #[test] fn empty()  { assert!(validate_target("").is_err()); }
    #[test] fn shell()  { assert!(validate_target("127.0.0.1; rm -rf /").is_err()); }
}
