use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserInfo {
    pub id: String,
    pub name: String,
    pub exec_path: String,
    pub icon_name: String,
}

pub fn browser_matches_id(browser: &BrowserInfo, requested_id: &str) -> bool {
    let requested = normalize_browser_id(requested_id);
    normalize_browser_id(&browser.id) == requested
        || normalize_browser_id(&browser.icon_name) == requested
}

pub fn normalize_browser_id(value: &str) -> String {
    let compact: String = value
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|character| *character != ' ' && *character != '_' && *character != '-')
        .collect();

    match compact.as_str() {
        "msedge" | "microsoftedge" => "edge".to_string(),
        "googlechrome" => "chrome".to_string(),
        "mozillafirefox" => "firefox".to_string(),
        other => other.to_string(),
    }
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::detect_browsers;

#[cfg(target_os = "linux")]
pub use linux::detect_browsers;
