//! Penbreed Scope Engine.
//! Blocks malicious targets before they reach the execution layer.
//! Accepts bare IPs, bare domains, and full http(s) URLs.

use regex::Regex;
use std::net::IpAddr;
use std::str::FromStr;

pub fn validate_target(target: &str) -> Result<(), String> {
    if target.is_empty() || target.len() > 2048 {
        return Err("Target length must be between 1 and 2048 characters".into());
    }

    // Reject shell metacharacters — this is the injection defense
    let invalid_chars = [';', '|', '&', '$', '`', '>', '<', '(', ')', '\n', '\r', ' '];
    if target.contains(|c| invalid_chars.contains(&c)) {
        return Err("Target contains invalid characters".into());
    }

    // Bare IP? Accept immediately (handles ::1, 127.0.0.1, etc.)
    if IpAddr::from_str(target).is_ok() {
        return Ok(());
    }

    // Strip http(s):// scheme if present
    let host = if let Some(rest) = target.strip_prefix("https://") {
        rest
    } else if let Some(rest) = target.strip_prefix("http://") {
        rest
    } else {
        target
    };

    // Strip path, query, fragment
    let host = host
        .split(|c: char| c == '/' || c == '?' || c == '#')
        .next()
        .unwrap_or(host);

    // Strip port — but preserve IPv6 bracket notation
    let (host, _port) = if host.starts_with('[') {
        // IPv6 in brackets: [::1]:8080
        match host.find(']') {
            Some(i) => (&host[..=i], Some(&host[i + 1..])),
            None => (host, None),
        }
    } else {
        match host.find(':') {
            Some(i) => (&host[..i], Some(&host[i + 1..])),
            None => (host, None),
        }
    };

    // Unwrap IPv6 brackets
    let host = host.trim_start_matches('[').trim_end_matches(']');

    if host.is_empty() {
        return Err("Target host is empty".into());
    }

    // Re-check IP (handles [::1] → ::1)
    if IpAddr::from_str(host).is_ok() {
        return Ok(());
    }

    // Domain validation
    let domain_regex = Regex::new(r"^([a-zA-Z0-9]([a-zA-Z0-9-]*[a-zA-Z0-9])?\.)+[a-zA-Z]{2,}$").unwrap();
    if domain_regex.is_match(host) {
        return Ok(());
    }

    Err(format!(
        "Target '{}' is not a valid IP address, domain, or http(s) URL",
        target
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn accepts_ipv4()       { assert!(validate_target("127.0.0.1").is_ok()); }
    #[test] fn accepts_ipv6()       { assert!(validate_target("::1").is_ok()); }
    #[test] fn accepts_domain()     { assert!(validate_target("example.com").is_ok()); }
    #[test] fn accepts_http_url()   { assert!(validate_target("http://example.com").is_ok()); }
    #[test] fn accepts_https_url()  { assert!(validate_target("https://example.com").is_ok()); }
    #[test] fn accepts_url_path()   { assert!(validate_target("https://example.com/path?x=1").is_ok()); }
    #[test] fn accepts_url_port()   { assert!(validate_target("https://example.com:8443/").is_ok()); }
    #[test] fn accepts_nwu()        { assert!(validate_target("https://nwu.edu.ng").is_ok()); }
    #[test] fn accepts_ip_with_port(){ assert!(validate_target("10.0.0.1:80").is_ok()); }
    #[test] fn rejects_empty()      { assert!(validate_target("").is_err()); }
    #[test] fn rejects_shell()      { assert!(validate_target("127.0.0.1; rm -rf /").is_err()); }
    #[test] fn rejects_pipe()       { assert!(validate_target("example.com | cat /etc/passwd").is_err()); }
    #[test] fn rejects_garbage()    { assert!(validate_target("not a target at all!").is_err()); }
}
