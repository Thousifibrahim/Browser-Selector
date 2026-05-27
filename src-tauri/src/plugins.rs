use crate::config::AppConfig;

pub struct RouteContext<'a> {
    pub url: &'a str,
    pub host: String,
}

pub enum RouteDecision {
    Browser(String),
    Ask,
}

pub trait RoutingPlugin {
    fn id(&self) -> &'static str;
    fn decide(&self, context: &RouteContext<'_>, config: &AppConfig) -> RouteDecision;
}

pub struct DomainRulesPlugin;

impl RoutingPlugin for DomainRulesPlugin {
    fn id(&self) -> &'static str {
        "domain-rules"
    }

    fn decide(&self, context: &RouteContext<'_>, config: &AppConfig) -> RouteDecision {
        if context.url.trim().is_empty() {
            return RouteDecision::Ask;
        }

        config
            .find_rule_for_host(&context.host)
            .map(RouteDecision::Browser)
            .unwrap_or(RouteDecision::Ask)
    }
}

pub fn route_context(url: &str) -> Option<RouteContext<'_>> {
    let parsed = url::Url::parse(url).ok()?;
    let host = parsed.host_str()?.to_string();

    Some(RouteContext { url, host })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::DomainRule;

    #[test]
    fn test_domain_rules_plugin_routes_known_host() {
        let mut config = AppConfig::default();
        config.rules.push(DomainRule {
            pattern: "github.com".to_string(),
            browser_id: "firefox".to_string(),
        });

        let context = route_context("https://github.com/features").unwrap();
        match DomainRulesPlugin.decide(&context, &config) {
            RouteDecision::Browser(browser_id) => assert_eq!(browser_id, "firefox"),
            RouteDecision::Ask => panic!("expected a browser route"),
        }
    }

    #[test]
    fn test_domain_rules_plugin_asks_without_match() {
        let config = AppConfig::default();
        let context = route_context("https://example.com").unwrap();

        match DomainRulesPlugin.decide(&context, &config) {
            RouteDecision::Browser(_) => panic!("expected ask decision"),
            RouteDecision::Ask => {}
        }
    }
}
