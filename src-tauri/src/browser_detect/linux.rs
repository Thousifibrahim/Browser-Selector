use super::BrowserInfo;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub fn detect_browsers() -> Vec<BrowserInfo> {
    let mut browsers = Vec::new();
    let mut seen_execs: HashSet<String> = HashSet::new();

    let desktop_dirs = get_desktop_dirs();

    for dir in &desktop_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("desktop") {
                    if let Some(browser) = parse_desktop_file(&path) {
                        if seen_execs.insert(browser.exec_path.clone()) {
                            browsers.push(browser);
                        }
                    }
                }
            }
        }
    }

    // Fallback: check for common browsers in PATH
    if browsers.is_empty() {
        let known = [
            ("firefox", "Firefox"),
            ("google-chrome", "Google Chrome"),
            ("google-chrome-stable", "Google Chrome"),
            ("chromium", "Chromium"),
            ("chromium-browser", "Chromium"),
            ("brave-browser", "Brave"),
            ("vivaldi", "Vivaldi"),
            ("opera", "Opera"),
            ("waterfox", "Waterfox"),
            ("librewolf", "LibreWolf"),
            ("falkon", "Falkon"),
            ("midori", "Midori"),
            ("epiphany", "GNOME Web"),
        ];
        for (cmd, name) in &known {
            if let Ok(output) = std::process::Command::new("which").arg(cmd).output() {
                if output.status.success() {
                    let exec_path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if seen_execs.insert(exec_path.clone()) {
                        let id = cmd.replace('-', "_");
                        let icon_name = classify_browser_icon(&id);
                        browsers.push(BrowserInfo {
                            id,
                            name: name.to_string(),
                            exec_path,
                            icon_name,
                        });
                    }
                }
            }
        }
    }

    browsers
}

fn get_desktop_dirs() -> Vec<String> {
    let mut dirs = vec![
        "/usr/share/applications".to_string(),
        "/usr/local/share/applications".to_string(),
    ];

    if let Ok(home) = std::env::var("HOME") {
        dirs.push(format!("{}/.local/share/applications", home));
        // Flatpak
        dirs.push(format!(
            "{}/.local/share/flatpak/exports/share/applications",
            home
        ));
    }

    // Snap
    dirs.push("/var/lib/snapd/desktop/applications".to_string());

    dirs
}

fn parse_desktop_file(path: &Path) -> Option<BrowserInfo> {
    let content = fs::read_to_string(path).ok()?;

    let mut in_desktop_entry = false;
    let mut name = String::new();
    let mut exec = String::new();
    let mut icon = String::new();
    let mut categories = String::new();
    let mut mime_type = String::new();
    let mut no_display = false;

    for line in content.lines() {
        let line = line.trim();
        if line == "[Desktop Entry]" {
            in_desktop_entry = true;
            continue;
        }
        if line.starts_with('[') {
            if in_desktop_entry {
                break; // Done with Desktop Entry section
            }
            continue;
        }
        if !in_desktop_entry {
            continue;
        }

        if let Some(val) = line.strip_prefix("Name=") {
            if name.is_empty() {
                name = val.to_string();
            }
        } else if let Some(val) = line.strip_prefix("Exec=") {
            exec = val.to_string();
        } else if let Some(val) = line.strip_prefix("Icon=") {
            icon = val.to_string();
        } else if let Some(val) = line.strip_prefix("Categories=") {
            categories = val.to_string();
        } else if let Some(val) = line.strip_prefix("MimeType=") {
            mime_type = val.to_string();
        } else if let Some(val) = line.strip_prefix("NoDisplay=") {
            no_display = val.trim().eq_ignore_ascii_case("true");
        }
    }

    if no_display {
        return None;
    }

    // Must be a web browser
    let is_browser = categories.to_lowercase().contains("webbrowser")
        || mime_type.contains("x-scheme-handler/http");
    if !is_browser {
        return None;
    }

    if name.is_empty() || exec.is_empty() {
        return None;
    }

    // Clean exec: remove %u, %U, %f, %F and field codes
    let exec_path = exec.split_whitespace().next()?.to_string();

    let id = Path::new(&exec_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase().replace('-', "_"))
        .unwrap_or_else(|| name.to_lowercase().replace(' ', "_"));

    let icon_name = classify_browser_icon(&id);

    Some(BrowserInfo {
        id,
        name,
        exec_path,
        icon_name,
    })
}

fn classify_browser_icon(id: &str) -> String {
    if id.contains("chrome") && !id.contains("chromium") {
        "chrome".to_string()
    } else if id.contains("firefox") {
        "firefox".to_string()
    } else if id.contains("edge") || id.contains("msedge") {
        "edge".to_string()
    } else if id.contains("brave") {
        "brave".to_string()
    } else if id.contains("opera") {
        "opera".to_string()
    } else if id.contains("waterfox") {
        "waterfox".to_string()
    } else if id.contains("librewolf") {
        "librewolf".to_string()
    } else if id.contains("falkon") {
        "falkon".to_string()
    } else if id.contains("midori") {
        "midori".to_string()
    } else if id.contains("epiphany") || id.contains("gnome_web") {
        "epiphany".to_string()
    } else if id.contains("vivaldi") {
        "vivaldi".to_string()
    } else if id.contains("chromium") {
        "chromium".to_string()
    } else if id.contains("tor") {
        "tor".to_string()
    } else {
        "generic".to_string()
    }
}
