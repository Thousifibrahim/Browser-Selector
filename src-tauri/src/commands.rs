use crate::browser_detect::{
    browser_matches_id, detect_browsers, normalize_browser_id, BrowserInfo,
};
use crate::browser_launch::{
    launch_browser, launch_browser_home, launch_browser_home_with_args, launch_browser_with_args,
};
use crate::config::AppConfig;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::{State, Window};

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub target_url: Mutex<Option<String>>,
    pub browsers: Mutex<Vec<BrowserInfo>>,
}

fn ordered_visible_browsers(
    mut browsers: Vec<BrowserInfo>,
    config: &AppConfig,
) -> Vec<BrowserInfo> {
    browsers.retain(|browser| !config.hidden_browsers.contains(&browser.id));

    if !config.browser_order.is_empty() {
        browsers.sort_by(|a, b| {
            let pos_a = config
                .browser_order
                .iter()
                .position(|id| id == &a.id)
                .unwrap_or(usize::MAX);
            let pos_b = config
                .browser_order
                .iter()
                .position(|id| id == &b.id)
                .unwrap_or(usize::MAX);
            pos_a.cmp(&pos_b)
        });
    }

    browsers.truncate(9);
    browsers
}

fn find_browser(browsers: &[BrowserInfo], browser_id: &str) -> Result<BrowserInfo, String> {
    browsers
        .iter()
        .find(|browser| browser_matches_id(browser, browser_id))
        .cloned()
        .ok_or_else(|| format!("Browser not found: {}", browser_id))
}

fn close_after_launch(window: Window) {
    let _ = window.close();
    thread::spawn(|| {
        thread::sleep(Duration::from_millis(80));
        std::process::exit(0);
    });
}

fn save_last_used(state: &State<AppState>, browser: &BrowserInfo) {
    let mut config = state.config.lock().unwrap();
    config.last_used_browser = Some(browser.id.clone());
    let _ = config.save();
}

#[tauri::command]
pub fn get_browsers(state: State<AppState>) -> Vec<BrowserInfo> {
    let config = state.config.lock().unwrap();
    let browsers = state.browsers.lock().unwrap().clone();
    ordered_visible_browsers(browsers, &config)
}

#[tauri::command]
pub fn refresh_browsers(state: State<AppState>) -> Vec<BrowserInfo> {
    let detected = detect_browsers();
    {
        let mut cache = state.browsers.lock().unwrap();
        *cache = detected.clone();
    }

    let config = state.config.lock().unwrap();
    ordered_visible_browsers(detected, &config)
}

#[tauri::command]
pub fn get_target_url(state: State<AppState>) -> Option<String> {
    state.target_url.lock().unwrap().clone()
}

#[tauri::command]
pub fn open_in_browser(
    browser_id: String,
    url: String,
    state: State<AppState>,
    window: Window,
) -> Result<(), String> {
    let browsers = state.browsers.lock().unwrap().clone();
    let browser = find_browser(&browsers, &browser_id)?;

    launch_browser(&browser.exec_path, &url)?;

    save_last_used(&state, &browser);
    close_after_launch(window);

    Ok(())
}

#[tauri::command]
pub fn open_browser_home(
    browser_id: String,
    state: State<AppState>,
    window: Window,
) -> Result<(), String> {
    let browsers = state.browsers.lock().unwrap().clone();
    let browser = find_browser(&browsers, &browser_id)?;

    launch_browser_home(&browser.exec_path)?;

    save_last_used(&state, &browser);
    close_after_launch(window);

    Ok(())
}

pub(crate) fn private_args_for_browser(browser_id: &str) -> &'static [&'static str] {
    match normalize_browser_id(browser_id).as_str() {
        "chrome" | "chromium" | "edge" | "brave" | "opera" | "vivaldi" => &["--incognito"],
        "firefox" | "tor" => &["--private-window"],
        _ => &[],
    }
}

#[tauri::command]
pub fn open_in_browser_private(
    browser_id: String,
    url: String,
    state: State<AppState>,
    window: Window,
) -> Result<(), String> {
    let browsers = state.browsers.lock().unwrap().clone();
    let browser = find_browser(&browsers, &browser_id)?;

    let private_args = private_args_for_browser(&browser.id);
    launch_browser_with_args(&browser.exec_path, &url, private_args)?;

    save_last_used(&state, &browser);
    close_after_launch(window);

    Ok(())
}

#[tauri::command]
pub fn open_browser_home_private(
    browser_id: String,
    state: State<AppState>,
    window: Window,
) -> Result<(), String> {
    let browsers = state.browsers.lock().unwrap().clone();
    let browser = find_browser(&browsers, &browser_id)?;

    let private_args = private_args_for_browser(&browser.id);
    launch_browser_home_with_args(&browser.exec_path, private_args)?;

    save_last_used(&state, &browser);
    close_after_launch(window);

    Ok(())
}

#[tauri::command]
pub fn get_config(state: State<AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
pub fn save_config(new_config: AppConfig, state: State<AppState>) -> Result<(), String> {
    let mut config = state.config.lock().unwrap();
    *config = new_config;
    config.save()
}

#[tauri::command]
pub fn get_rule_match(url: String, state: State<AppState>) -> Option<String> {
    let config = state.config.lock().unwrap();
    config.find_rule_for_url(&url)
}
