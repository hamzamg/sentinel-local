use super::*;
use crate::loader::validate_rule;

/// Change only the top-level `enabled` value in a rule file, preserving the
/// rest of the TOML and its comments. The caller must first resolve the path
/// from the loaded rule set, not from the WebView.
pub fn set_rule_enabled_file(path: &Path, enabled: bool) -> Result<()> {
    let original = std::fs::read_to_string(path)?;
    let mut document = original
        .parse::<toml_edit::DocumentMut>()
        .map_err(|error| {
            SentinelError::Validation(format!("rule file {}: {error}", path.display()))
        })?;
    let item = document.get_mut("enabled").ok_or_else(|| {
        SentinelError::Validation("rule file has no top-level enabled value".into())
    })?;
    let value = item
        .as_value_mut()
        .ok_or_else(|| SentinelError::Validation("rule enabled value is not a scalar".into()))?;
    let decor = value.decor().clone();
    *value = toml_edit::Value::from(enabled);
    *value.decor_mut() = decor;
    let output = document.to_string();
    let rule: Rule = toml::from_str(&output).map_err(|error| {
        SentinelError::Validation(format!("rule file {}: {error}", path.display()))
    })?;
    validate_rule(&rule)?;
    std::fs::write(path, output)?;
    Ok(())
}
