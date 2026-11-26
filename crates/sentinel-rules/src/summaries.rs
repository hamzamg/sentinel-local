use super::*;

/// Rule summaries for the UI without exposing raw files.
pub fn rule_summaries(rules: &RuleSet) -> Vec<BTreeMap<String, String>> {
    rules
        .rules
        .iter()
        .map(|rule| {
            let mut map = BTreeMap::new();
            map.insert("id".into(), rule.id.clone());
            map.insert("name".into(), rule.name.clone());
            map.insert("severity".into(), rule.severity.clone());
            map.insert("enabled".into(), rule.enabled.to_string());
            map.insert("path".into(), rule.source_path.clone());
            map.insert("description".into(), rule.description.clone());
            map
        })
        .collect()
}
