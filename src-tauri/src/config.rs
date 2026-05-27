use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const ENCRYPTED_CONFIG_PREFIX: &str = "PORTWAY-DPAPI-V1\n";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub version: u32,
    pub theme: String,
    pub last_used_browser: Option<String>,
    pub show_hotkeys: bool,
    pub remember_per_domain: bool,
    pub mask_urls: bool,
    pub encrypt_config: bool,
    pub browser_order: Vec<String>,
    pub hidden_browsers: Vec<String>,
    pub rules: Vec<DomainRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainRule {
    pub pattern: String,
    pub browser_id: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            theme: "system".to_string(),
            last_used_browser: None,
            show_hotkeys: true,
            remember_per_domain: false,
            mask_urls: true,
            encrypt_config: true,
            browser_order: Vec::new(),
            hidden_browsers: Vec::new(),
            rules: Vec::new(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("browser-hub");

        if !config_dir.exists() {
            let _ = fs::create_dir_all(&config_dir);
        }

        config_dir.join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(&path) {
            Ok(content) => match config_content_to_json(&content)
                .and_then(|json| parse_config_json(&json).map_err(|error| error.to_string()))
            {
                Ok(mut config) => {
                    config.sanitize();
                    config
                }
                Err(_) => {
                    let backup = path.with_extension("json.bak");
                    let _ = fs::copy(&path, &backup);
                    Self::default()
                }
            },
            Err(_) => Self::default(),
        }
    }

    fn sanitize(&mut self) {
        if self.version == 0 {
            self.version = 1;
        }

        if self.theme != "dark" && self.theme != "light" && self.theme != "system" {
            self.theme = "system".to_string();
        }

        if self.rules.len() > 500 {
            self.rules.truncate(500);
        }

        self.rules
            .retain(|rule| !rule.pattern.is_empty() && !rule.browser_id.is_empty());
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }

        let json = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        let content = if self.encrypt_config {
            encrypt_config_json(json.as_bytes())?
        } else {
            json
        };

        fs::write(&path, content).map_err(|error| error.to_string())?;
        Ok(())
    }

    pub fn find_rule_for_url(&self, url_str: &str) -> Option<String> {
        let parsed = url::Url::parse(url_str).ok()?;
        let host = parsed.host_str()?;

        self.find_rule_for_host(host)
    }

    pub fn find_rule_for_host(&self, host: &str) -> Option<String> {
        let normalized_host = host.to_lowercase();

        for rule in &self.rules {
            if matches_pattern(&rule.pattern, &normalized_host) {
                return Some(rule.browser_id.clone());
            }
        }

        None
    }
}

fn config_content_to_json(content: &str) -> Result<String, String> {
    if let Some(encrypted) = content.strip_prefix(ENCRYPTED_CONFIG_PREFIX) {
        return decrypt_config_json(encrypted.trim());
    }

    Ok(content.to_string())
}

fn parse_config_json(content: &str) -> Result<AppConfig, serde_json::Error> {
    serde_json::from_str(content.trim_start_matches('\u{feff}'))
}

fn encrypt_config_json(json: &[u8]) -> Result<String, String> {
    protect_config_bytes(json)
        .map(|bytes| format!("{}{}", ENCRYPTED_CONFIG_PREFIX, encode_hex(&bytes)))
}

fn decrypt_config_json(encrypted_hex: &str) -> Result<String, String> {
    let encrypted = decode_hex(encrypted_hex)?;
    let decrypted = unprotect_config_bytes(&encrypted)?;
    String::from_utf8(decrypted).map_err(|error| error.to_string())
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);

    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }

    output
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if value.len() % 2 != 0 {
        return Err("Encrypted config has an invalid length".to_string());
    }

    let mut bytes = Vec::with_capacity(value.len() / 2);
    let mut chars = value.as_bytes().chunks_exact(2);

    for pair in &mut chars {
        let high = hex_value(pair[0])?;
        let low = hex_value(pair[1])?;
        bytes.push((high << 4) | low);
    }

    Ok(bytes)
}

fn hex_value(byte: u8) -> Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err("Encrypted config is not valid hex".to_string()),
    }
}

#[cfg(windows)]
fn protect_config_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            data_in: *mut DataBlob,
            data_description: *const u16,
            optional_entropy: *mut DataBlob,
            reserved: *mut c_void,
            prompt_struct: *mut c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    let mut input = DataBlob {
        cb_data: bytes.len() as u32,
        pb_data: bytes.as_ptr() as *mut u8,
    };
    let mut output = DataBlob {
        cb_data: 0,
        pb_data: null_mut(),
    };

    let success = unsafe {
        CryptProtectData(
            &mut input,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            0,
            &mut output,
        )
    };

    if success == 0 || output.pb_data.is_null() {
        return Err("Windows DPAPI failed to encrypt Portway config".to_string());
    }

    let protected = unsafe {
        let data = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec();
        LocalFree(output.pb_data as *mut c_void);
        data
    };

    Ok(protected)
}

#[cfg(windows)]
fn unprotect_config_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptUnprotectData(
            data_in: *mut DataBlob,
            data_description: *mut *mut u16,
            optional_entropy: *mut DataBlob,
            reserved: *mut c_void,
            prompt_struct: *mut c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    let mut input = DataBlob {
        cb_data: bytes.len() as u32,
        pb_data: bytes.as_ptr() as *mut u8,
    };
    let mut output = DataBlob {
        cb_data: 0,
        pb_data: null_mut(),
    };

    let success = unsafe {
        CryptUnprotectData(
            &mut input,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            0,
            &mut output,
        )
    };

    if success == 0 || output.pb_data.is_null() {
        return Err("Windows DPAPI failed to decrypt Portway config".to_string());
    }

    let unprotected = unsafe {
        let data = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec();
        LocalFree(output.pb_data as *mut c_void);
        data
    };

    Ok(unprotected)
}

#[cfg(not(windows))]
fn protect_config_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    Ok(bytes.to_vec())
}

#[cfg(not(windows))]
fn unprotect_config_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    Ok(bytes.to_vec())
}

fn matches_pattern(pattern: &str, host: &str) -> bool {
    if let Some(suffix) = pattern.strip_prefix("*.") {
        host == suffix || host.ends_with(&format!(".{}", suffix))
    } else {
        host == pattern
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_matching() {
        assert!(matches_pattern("github.com", "github.com"));
        assert!(!matches_pattern("github.com", "api.github.com"));
        assert!(matches_pattern("*.github.com", "api.github.com"));
        assert!(matches_pattern("*.github.com", "github.com"));
        assert!(!matches_pattern("*.github.com", "fakegithub.com"));
    }

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(config.version, 1);
        assert_eq!(config.theme, "system");
        assert!(config.last_used_browser.is_none());
        assert!(config.show_hotkeys);
        assert!(!config.remember_per_domain);
        assert!(config.mask_urls);
        assert!(config.encrypt_config);
        assert!(config.browser_order.is_empty());
        assert!(config.hidden_browsers.is_empty());
        assert!(config.rules.is_empty());
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let mut config = AppConfig::default();
        config.last_used_browser = Some("firefox".to_string());
        config.browser_order = vec!["firefox".to_string(), "chrome".to_string()];
        config.rules.push(DomainRule {
            pattern: "*.github.com".to_string(),
            browser_id: "firefox".to_string(),
        });

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: AppConfig = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.last_used_browser, Some("firefox".to_string()));
        assert_eq!(deserialized.browser_order.len(), 2);
        assert_eq!(deserialized.rules.len(), 1);
        assert_eq!(deserialized.rules[0].pattern, "*.github.com");
    }

    #[test]
    fn test_config_parses_utf8_bom() {
        let json = "\u{feff}{\"version\":1,\"theme\":\"dark\",\"last_used_browser\":null,\"show_hotkeys\":true,\"remember_per_domain\":true,\"browser_order\":[],\"hidden_browsers\":[],\"rules\":[{\"pattern\":\"github.com\",\"browser_id\":\"chrome\"}]}";
        let config = parse_config_json(json).unwrap();

        assert!(config.remember_per_domain);
        assert_eq!(config.rules[0].browser_id, "chrome");
        assert!(config.mask_urls);
        assert!(config.encrypt_config);
    }

    #[test]
    fn test_config_content_reads_plain_json() {
        let json = "{\"version\":1,\"theme\":\"system\"}";
        assert_eq!(config_content_to_json(json).unwrap(), json);
    }

    #[cfg(windows)]
    #[test]
    fn test_config_encryption_roundtrip() {
        let json = "{\"version\":1,\"theme\":\"system\"}";
        let encrypted = encrypt_config_json(json.as_bytes()).unwrap();
        assert!(encrypted.starts_with(ENCRYPTED_CONFIG_PREFIX));
        assert_ne!(encrypted, json);
        assert_eq!(config_content_to_json(&encrypted).unwrap(), json);
    }

    #[test]
    fn test_corrupted_json_returns_default() {
        let result: AppConfig = serde_json::from_str("{ invalid json !!!").unwrap_or_default();
        assert_eq!(result.version, 1);
        assert_eq!(result.theme, "system");
    }

    #[test]
    fn test_partial_json_fills_defaults() {
        let json = r#"{"version":2,"theme":"light"}"#;
        let result: Result<AppConfig, _> = serde_json::from_str(json);
        let config = result.unwrap_or_default();
        assert!(config.rules.is_empty());
    }

    #[test]
    fn test_find_rule_for_url_no_rules() {
        let config = AppConfig::default();
        assert!(config.find_rule_for_url("https://github.com").is_none());
    }

    #[test]
    fn test_find_rule_for_url_exact_match() {
        let mut config = AppConfig::default();
        config.rules.push(DomainRule {
            pattern: "github.com".to_string(),
            browser_id: "firefox".to_string(),
        });

        assert_eq!(
            config.find_rule_for_url("https://github.com/user/repo"),
            Some("firefox".to_string())
        );
    }

    #[test]
    fn test_find_rule_for_url_wildcard_match() {
        let mut config = AppConfig::default();
        config.rules.push(DomainRule {
            pattern: "*.google.com".to_string(),
            browser_id: "chrome".to_string(),
        });

        assert_eq!(
            config.find_rule_for_url("https://mail.google.com"),
            Some("chrome".to_string())
        );
        assert_eq!(
            config.find_rule_for_url("https://google.com"),
            Some("chrome".to_string())
        );
        assert!(config.find_rule_for_url("https://notgoogle.com").is_none());
    }

    #[test]
    fn test_find_rule_for_url_invalid_url() {
        let config = AppConfig::default();
        assert!(config.find_rule_for_url("not-a-url").is_none());
        assert!(config.find_rule_for_url("").is_none());
    }

    #[test]
    fn test_find_rule_first_match_wins() {
        let mut config = AppConfig::default();
        config.rules.push(DomainRule {
            pattern: "github.com".to_string(),
            browser_id: "firefox".to_string(),
        });
        config.rules.push(DomainRule {
            pattern: "github.com".to_string(),
            browser_id: "chrome".to_string(),
        });

        assert_eq!(
            config.find_rule_for_url("https://github.com"),
            Some("firefox".to_string())
        );
    }

    #[test]
    fn test_very_long_url() {
        let config = AppConfig::default();
        let long_path = "a".repeat(10_000);
        let url = format!("https://google.com/{}", long_path);
        assert!(config.find_rule_for_url(&url).is_none());
    }
}
