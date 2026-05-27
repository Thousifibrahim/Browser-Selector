use std::process::Command;

/// Maximum URL length we'll accept (16KB is generous; browsers typically handle ~2KB)
const MAX_URL_LENGTH: usize = 16_384;

fn validate_exec_path(exec_path: &str) -> Result<(), String> {
    if exec_path.is_empty() {
        return Err("Empty browser path".to_string());
    }

    if exec_path.contains("..") {
        return Err("Invalid browser path".to_string());
    }

    Ok(())
}

fn validate_launch_inputs(exec_path: &str, url: &str) -> Result<String, String> {
    validate_exec_path(exec_path)?;

    // Reject excessively long URLs
    if url.len() > MAX_URL_LENGTH {
        return Err(format!(
            "URL too long ({} bytes, max {})",
            url.len(),
            MAX_URL_LENGTH
        ));
    }

    // Validate the URL before passing to the browser
    let parsed = url::Url::parse(url).map_err(|e| format!("Invalid URL: {}", e))?;

    // Only allow safe schemes
    match parsed.scheme() {
        "http" | "https" | "file" | "ftp" => {}
        scheme => return Err(format!("Blocked scheme: {}", scheme)),
    }

    Ok(parsed.as_str().to_string())
}

pub fn launch_browser_home(exec_path: &str) -> Result<(), String> {
    validate_exec_path(exec_path)?;

    Command::new(exec_path)
        .spawn()
        .map_err(|e| format!("Failed to launch browser: {}", e))?;

    Ok(())
}

pub fn launch_browser_home_with_args(exec_path: &str, args: &[&str]) -> Result<(), String> {
    validate_exec_path(exec_path)?;

    let mut cmd = Command::new(exec_path);
    for arg in args {
        cmd.arg(arg);
    }

    cmd.spawn()
        .map_err(|e| format!("Failed to launch browser: {}", e))?;

    Ok(())
}

pub fn launch_browser(exec_path: &str, url: &str) -> Result<(), String> {
    let url_str = validate_launch_inputs(exec_path, url)?;

    Command::new(exec_path)
        .arg(url_str)
        .spawn()
        .map_err(|e| format!("Failed to launch browser: {}", e))?;

    Ok(())
}

pub fn launch_browser_with_args(exec_path: &str, url: &str, args: &[&str]) -> Result<(), String> {
    let url_str = validate_launch_inputs(exec_path, url)?;

    let mut cmd = Command::new(exec_path);
    for arg in args {
        cmd.arg(arg);
    }

    cmd.arg(url_str)
        .spawn()
        .map_err(|e| format!("Failed to launch browser: {}", e))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_http_url() {
        // We can't actually launch a browser in tests, but we can test validation
        let result = launch_browser("nonexistent_browser_path_for_test", "https://example.com");
        // Should fail at spawning, not at validation
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Failed to launch"));
    }

    #[test]
    fn test_blocked_javascript_scheme() {
        let result = launch_browser("test", "javascript:alert(1)");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Blocked scheme"));
    }

    #[test]
    fn test_blocked_data_scheme() {
        let result = launch_browser("test", "data:text/html,<h1>hi</h1>");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Blocked scheme"));
    }

    #[test]
    fn test_invalid_url() {
        let result = launch_browser("test", "not a url at all");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid URL"));
    }

    #[test]
    fn test_empty_url() {
        let result = launch_browser("test", "");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_exec_path() {
        let result = launch_browser("", "https://example.com");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Empty browser path"));
    }

    #[test]
    fn test_home_launch_validates_exec_path() {
        let result = launch_browser_home("");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Empty browser path"));
    }

    #[test]
    fn test_home_private_launch_validates_path_traversal() {
        let result = launch_browser_home_with_args("../../browser", &["--incognito"]);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid browser path"));
    }

    #[test]
    fn test_path_traversal_blocked() {
        let result = launch_browser("../../etc/passwd", "https://example.com");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid browser path"));
    }

    #[test]
    fn test_very_long_url_rejected() {
        let long_url = format!("https://example.com/{}", "a".repeat(MAX_URL_LENGTH));
        let result = launch_browser("test", &long_url);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("URL too long"));
    }

    #[test]
    fn test_allowed_schemes() {
        // file:// should be allowed
        let result = launch_browser("nonexistent", "file:///tmp/test.html");
        assert!(result.unwrap_err().contains("Failed to launch"));

        // ftp:// should be allowed
        let result = launch_browser("nonexistent", "ftp://ftp.example.com/file");
        assert!(result.unwrap_err().contains("Failed to launch"));
    }
}
