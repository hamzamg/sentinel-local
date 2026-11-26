use std::collections::BTreeMap;

pub(crate) fn field(fields: &BTreeMap<String, String>, names: &[&str]) -> Option<String> {
    for name in names {
        if let Some(value) = fields.get(*name) {
            let value = value.trim();
            if !value.is_empty() && value != "-" {
                return Some(value.to_string());
            }
        }
    }
    None
}
