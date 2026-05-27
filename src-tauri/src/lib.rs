mod browser_detect;
mod browser_launch;
mod commands;
mod config;
mod plugins;

use browser_detect::{browser_matches_id, detect_browsers, BrowserInfo};
use browser_launch::{
    launch_browser, launch_browser_home, launch_browser_home_with_args, launch_browser_with_args,
};
use commands::private_args_for_browser;
use commands::AppState;
use config::AppConfig;
use plugins::{route_context, DomainRulesPlugin, RouteDecision, RoutingPlugin};
use std::sync::Mutex;

pub fn run() {
    let mut config = AppConfig::load();
    let browsers = detect_browsers();
    let args: Vec<String> = std::env::args().skip(1).collect();

    if try_cli_launch(&args, &mut config, &browsers) {
        return;
    }

    // Extract URL from command line arguments (passed by OS when link is clicked)
    let target_url = args.iter().find(|arg| is_supported_url_arg(arg)).cloned();

    if let Some(url) = target_url.as_ref() {
        if route_remembered_url(&mut config, &browsers, url) {
            return;
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            config: Mutex::new(config),
            target_url: Mutex::new(target_url),
            browsers: Mutex::new(browsers),
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_browsers,
            commands::refresh_browsers,
            commands::get_target_url,
            commands::open_in_browser,
            commands::open_browser_home,
            commands::open_in_browser_private,
            commands::open_browser_home_private,
            commands::get_config,
            commands::save_config,
            commands::get_rule_match,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Portway");
}

fn is_supported_url_arg(arg: &str) -> bool {
    arg.starts_with("http://")
        || arg.starts_with("https://")
        || arg.starts_with("file://")
        || arg.starts_with("ftp://")
}

fn route_remembered_url(config: &mut AppConfig, browsers: &[BrowserInfo], url: &str) -> bool {
    if !config.remember_per_domain {
        return false;
    }

    let Some(context) = route_context(url) else {
        return false;
    };
    let plugin = DomainRulesPlugin;
    let _plugin_id = plugin.id();

    match plugin.decide(&context, config) {
        RouteDecision::Browser(browser_id) => {
            launch_known_browser(config, browsers, &browser_id, Some(url), false)
        }
        RouteDecision::Ask => false,
    }
}

fn try_cli_launch(args: &[String], config: &mut AppConfig, browsers: &[BrowserInfo]) -> bool {
    let Some(browser_id) = args
        .iter()
        .position(|arg| arg == "--browser")
        .and_then(|index| args.get(index + 1))
    else {
        return false;
    };

    let private = args
        .iter()
        .any(|arg| arg == "--private" || arg == "--incognito");
    let url = args
        .iter()
        .find(|arg| is_supported_url_arg(arg))
        .map(String::as_str);

    let _ = launch_known_browser(config, browsers, browser_id, url, private);
    true
}

fn launch_known_browser(
    config: &mut AppConfig,
    browsers: &[BrowserInfo],
    browser_id: &str,
    url: Option<&str>,
    private: bool,
) -> bool {
    let Some(browser) = browsers
        .iter()
        .find(|browser| browser_matches_id(browser, browser_id))
    else {
        return false;
    };

    let result = match (url, private) {
        (Some(url), true) => launch_browser_with_args(
            &browser.exec_path,
            url,
            private_args_for_browser(&browser.id),
        ),
        (Some(url), false) => launch_browser(&browser.exec_path, url),
        (None, true) => {
            launch_browser_home_with_args(&browser.exec_path, private_args_for_browser(&browser.id))
        }
        (None, false) => launch_browser_home(&browser.exec_path),
    };

    if result.is_ok() {
        config.last_used_browser = Some(browser.id.clone());
        let _ = config.save();
        return true;
    }

    false
}
