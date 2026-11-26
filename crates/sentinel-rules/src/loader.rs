use super::*;
use crate::evaluate::evaluate_rule;

impl RuleSet {
    pub fn load_dir(directory: &Path) -> Result<Self> {
        let mut paths = std::fs::read_dir(directory)
            .map_err(|error| {
                SentinelError::Collector(format!(
                    "cannot read rule directory {}: {error}",
                    directory.display()
                ))
            })?
            .filter_map(std::result::Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("toml"))
            .collect::<Vec<_>>();
        paths.sort();

        let mut rules = Vec::new();
        let mut seen = HashSet::new();
        let mut hash_input = String::new();
        for path in paths {
            let contents = std::fs::read_to_string(&path)?;
            let mut rule: Rule = toml::from_str(&contents).map_err(|error| {
                SentinelError::Validation(format!("rule file {}: {error}", path.display()))
            })?;
            rule.source_path = path.to_string_lossy().to_string();
            validate_rule(&rule).map_err(|error| {
                SentinelError::Validation(format!("rule file {}: {error}", path.display()))
            })?;
            if !seen.insert(rule.id.clone()) {
                return Err(SentinelError::Validation(format!(
                    "duplicate rule id {}",
                    rule.id
                )));
            }
            hash_input.push_str(&contents);
            rules.push(rule);
        }
        if rules.is_empty() {
            return Err(SentinelError::Validation(format!(
                "no detection rules found in {}",
                directory.display()
            )));
        }
        rules.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(Self {
            rules,
            loaded_at: now_utc(),
            content_hash: stable_key(&[&hash_input]),
        })
    }

    pub fn enabled_count(&self) -> usize {
        self.rules.iter().filter(|rule| rule.enabled).count()
    }

    pub fn evaluate(&self, fact: &Fact, context: &EvalContext) -> Vec<RuleHit> {
        if context.trusted {
            return Vec::new();
        }
        self.rules
            .iter()
            .filter(|rule| rule.enabled)
            .filter_map(|rule| evaluate_rule(rule, fact, context))
            .collect()
    }
}

pub(crate) fn validate_rule(rule: &Rule) -> Result<()> {
    if rule.id.trim().is_empty() {
        return Err(SentinelError::Validation("rule id is required".into()));
    }
    if rule.name.trim().is_empty() {
        return Err(SentinelError::Validation("rule name is required".into()));
    }
    if rule.base_score < 0 || rule.base_score > 100 {
        return Err(SentinelError::Validation(
            "base_score must be between 0 and 100".into(),
        ));
    }
    if !matches!(
        rule.severity.as_str(),
        "informational" | "low" | "medium" | "high" | "critical"
    ) {
        return Err(SentinelError::Validation(format!(
            "invalid severity {}",
            rule.severity
        )));
    }
    if !matches!(rule.confidence.as_str(), "low" | "medium" | "high") {
        return Err(SentinelError::Validation(format!(
            "invalid confidence {}",
            rule.confidence
        )));
    }
    if rule.event_kinds.is_empty() {
        return Err(SentinelError::Validation(
            "event_kinds must not be empty".into(),
        ));
    }
    let supported_sources = [
        "process", "network", "service", "task", "startup", "driver", "eventlog", "defender",
        "sysmon",
    ];
    for source in &rule.data_sources {
        if !supported_sources.contains(&source.as_str()) {
            return Err(SentinelError::Validation(format!(
                "unsupported data source {source}"
            )));
        }
    }
    if let Some(correlation) = &rule.correlation {
        if correlation.sequence.is_empty() && correlation.threshold == 0 {
            return Err(SentinelError::Validation(
                "correlation requires a sequence or threshold".into(),
            ));
        }
        if correlation.window_seconds == 0 || correlation.window_seconds > 86_400 {
            return Err(SentinelError::Validation(
                "correlation window must be between 1 second and 24 hours".into(),
            ));
        }
        if correlation.group_by != "entity_key" {
            return Err(SentinelError::Validation(
                "only group_by=entity_key is supported".into(),
            ));
        }
    }
    if rule.matcher.min_indicators > 8 {
        return Err(SentinelError::Validation(
            "min_indicators is unreasonably high".into(),
        ));
    }
    Ok(())
}
