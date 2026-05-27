use super::BrowserInfo;
use std::path::Path;
use winreg::enums::*;
use winreg::RegKey;
use winreg::HKEY;

pub fn detect_browsers() -> Vec<BrowserInfo> {
    let mut browsers = Vec::new();
    let mut seen_paths: Vec<String> = Vec::new();

    // Primary location: HKLM\SOFTWARE\Clients\StartMenuInternet
    scan_registry_key(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Clients\StartMenuInternet",
        &mut browsers,
        &mut seen_paths,
    );

    // WOW6432Node for 32-bit browsers on 64-bit systems
    scan_registry_key(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\WOW6432Node\Clients\StartMenuInternet",
        &mut browsers,
        &mut seen_paths,
    );

    // Per-user installations
    scan_registry_key(
        HKEY_CURRENT_USER,
        r"SOFTWARE\Clients\StartMenuInternet",
        &mut browsers,
        &mut seen_paths,
    );

    scan_common_paths(&mut browsers, &mut seen_paths);

    browsers
}

fn scan_common_paths(browsers: &mut Vec<BrowserInfo>, seen_paths: &mut Vec<String>) {
    let candidates = common_browser_candidates();

    for (id, name, icon_name, path) in candidates {
        if !Path::new(&path).exists() {
            continue;
        }

        let exec_lower = path.to_lowercase();
        if seen_paths.contains(&exec_lower) {
            continue;
        }

        seen_paths.push(exec_lower);
        browsers.push(BrowserInfo {
            id: id.to_string(),
            name: name.to_string(),
            exec_path: path,
            icon_name: icon_name.to_string(),
        });
    }
}

fn common_browser_candidates() -> Vec<(&'static str, &'static str, &'static str, String)> {
    let program_files =
        std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".to_string());
    let program_files_x86 = std::env::var("ProgramFiles(x86)")
        .unwrap_or_else(|_| r"C:\Program Files (x86)".to_string());
    let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();

    vec![
        (
            "chrome",
            "Google Chrome",
            "chrome",
            format!(r"{}\Google\Chrome\Application\chrome.exe", program_files),
        ),
        (
            "chrome",
            "Google Chrome",
            "chrome",
            format!(
                r"{}\Google\Chrome\Application\chrome.exe",
                program_files_x86
            ),
        ),
        (
            "edge",
            "Microsoft Edge",
            "edge",
            format!(
                r"{}\Microsoft\Edge\Application\msedge.exe",
                program_files_x86
            ),
        ),
        (
            "edge",
            "Microsoft Edge",
            "edge",
            format!(r"{}\Microsoft\Edge\Application\msedge.exe", program_files),
        ),
        (
            "firefox",
            "Mozilla Firefox",
            "firefox",
            format!(r"{}\Mozilla Firefox\firefox.exe", program_files),
        ),
        (
            "firefox",
            "Mozilla Firefox",
            "firefox",
            format!(r"{}\Mozilla Firefox\firefox.exe", program_files_x86),
        ),
        (
            "brave",
            "Brave",
            "brave",
            format!(
                r"{}\BraveSoftware\Brave-Browser\Application\brave.exe",
                program_files
            ),
        ),
        (
            "opera",
            "Opera",
            "opera",
            format!(r"{}\Programs\Opera\opera.exe", local_app_data),
        ),
        (
            "opera-gx",
            "Opera GX",
            "opera",
            format!(r"{}\Programs\Opera GX\opera.exe", local_app_data),
        ),
        (
            "vivaldi",
            "Vivaldi",
            "vivaldi",
            format!(r"{}\Vivaldi\Application\vivaldi.exe", local_app_data),
        ),
        (
            "vivaldi",
            "Vivaldi",
            "vivaldi",
            format!(r"{}\Vivaldi\Application\vivaldi.exe", program_files),
        ),
        (
            "chromium",
            "Chromium",
            "chromium",
            format!(r"{}\Chromium\Application\chrome.exe", local_app_data),
        ),
        (
            "waterfox",
            "Waterfox",
            "waterfox",
            format!(r"{}\Waterfox\waterfox.exe", program_files),
        ),
        (
            "librewolf",
            "LibreWolf",
            "librewolf",
            format!(r"{}\LibreWolf\librewolf.exe", program_files),
        ),
    ]
}

fn scan_registry_key(
    hive: HKEY,
    path: &str,
    browsers: &mut Vec<BrowserInfo>,
    seen_paths: &mut Vec<String>,
) {
    let hkey = match RegKey::predef(hive).open_subkey_with_flags(path, KEY_READ) {
        Ok(key) => key,
        Err(_) => return,
    };

    for subkey_name in hkey.enum_keys().filter_map(|k| k.ok()) {
        if let Some(browser) = read_browser_entry(&hkey, &subkey_name) {
            let exec_lower = browser.exec_path.to_lowercase();
            if !seen_paths.contains(&exec_lower) {
                seen_paths.push(exec_lower);
                browsers.push(browser);
            }
        }
    }
}

fn read_browser_entry(parent: &RegKey, subkey_name: &str) -> Option<BrowserInfo> {
    let subkey = parent.open_subkey_with_flags(subkey_name, KEY_READ).ok()?;

    // Get display name
    let name: String = subkey
        .get_value("")
        .ok()
        .unwrap_or_else(|| subkey_name.to_string());

    // Get executable path
    let cmd_key = subkey
        .open_subkey_with_flags(r"shell\open\command", KEY_READ)
        .ok()?;
    let raw_cmd: String = cmd_key.get_value("").ok()?;

    // Clean up the path (remove quotes and arguments)
    let exec_path = raw_cmd
        .trim_matches('"')
        .split('"')
        .next()
        .unwrap_or(&raw_cmd)
        .trim()
        .to_string();

    // Verify the executable exists
    if !Path::new(&exec_path).exists() {
        return None;
    }

    // Generate a stable ID from the exe filename
    let id = Path::new(&exec_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_else(|| subkey_name.to_lowercase());

    // Determine icon name for the frontend
    let icon_name = classify_browser_icon(&id, &name);

    Some(BrowserInfo {
        id,
        name,
        exec_path,
        icon_name,
    })
}

fn classify_browser_icon(id: &str, name: &str) -> String {
    let combined = format!("{} {}", id, name).to_lowercase();
    if combined.contains("chrome") && !combined.contains("chromium") {
        "chrome".to_string()
    } else if combined.contains("firefox") {
        "firefox".to_string()
    } else if combined.contains("edge") || combined.contains("msedge") {
        "edge".to_string()
    } else if combined.contains("brave") {
        "brave".to_string()
    } else if combined.contains("opera") {
        "opera".to_string()
    } else if combined.contains("waterfox") {
        "waterfox".to_string()
    } else if combined.contains("librewolf") {
        "librewolf".to_string()
    } else if combined.contains("falkon") {
        "falkon".to_string()
    } else if combined.contains("midori") {
        "midori".to_string()
    } else if combined.contains("epiphany") || combined.contains("gnome web") {
        "epiphany".to_string()
    } else if combined.contains("vivaldi") {
        "vivaldi".to_string()
    } else if combined.contains("chromium") {
        "chromium".to_string()
    } else if combined.contains("tor") {
        "tor".to_string()
    } else if combined.contains("safari") {
        "safari".to_string()
    } else {
        "generic".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_chrome() {
        assert_eq!(classify_browser_icon("chrome", "Google Chrome"), "chrome");
    }

    #[test]
    fn test_classify_firefox() {
        assert_eq!(
            classify_browser_icon("firefox", "Mozilla Firefox"),
            "firefox"
        );
    }

    #[test]
    fn test_classify_edge() {
        assert_eq!(classify_browser_icon("msedge", "Microsoft Edge"), "edge");
    }

    #[test]
    fn test_classify_brave() {
        assert_eq!(classify_browser_icon("brave", "Brave Browser"), "brave");
    }

    #[test]
    fn test_classify_chromium_not_chrome() {
        assert_eq!(classify_browser_icon("chromium", "Chromium"), "chromium");
    }

    #[test]
    fn test_classify_unknown() {
        assert_eq!(classify_browser_icon("unknown", "Unknown"), "generic");
    }

    #[test]
    fn test_classify_waterfox() {
        assert_eq!(classify_browser_icon("waterfox", "Waterfox"), "waterfox");
    }

    #[test]
    fn test_classify_librewolf() {
        assert_eq!(classify_browser_icon("librewolf", "LibreWolf"), "librewolf");
    }

    #[test]
    fn test_classify_opera() {
        assert_eq!(classify_browser_icon("opera", "Opera"), "opera");
    }

    #[test]
    fn test_classify_vivaldi() {
        assert_eq!(classify_browser_icon("vivaldi", "Vivaldi"), "vivaldi");
    }

    #[test]
    fn test_classify_tor() {
        assert_eq!(classify_browser_icon("torbrowser", "Tor Browser"), "tor");
    }
}
