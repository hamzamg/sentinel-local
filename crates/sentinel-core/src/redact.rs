//! Secret-pattern redaction for command lines and arguments.
//!
//! The redactor is intentionally conservative: it favors hiding a value over
//! preserving it. It is applied before persistence, display, reporting and
//! export. It is not a substitute for never storing secrets in the first place.

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passwd",
    "pwd",
    "passphrase",
    "secret",
    "client_secret",
    "api_key",
    "apikey",
    "api-key",
    "access_key",
    "secret_key",
    "auth_token",
    "token",
    "session_token",
    "authorization",
    "proxy-authorization",
    "cookie",
    "set-cookie",
    "connectionstring",
    "connection_string",
];

const DASH_KEYS: &[&str] = &[
    "--password",
    "-password",
    "--passwd",
    "--token",
    "--secret",
    "--api-key",
];

const TOKEN_PREFIXES: &[&str] = &[
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "AKIA",
    "ASIA",
    "sk-",
];

pub fn redact_text(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }
    let mut output = redact_key_values(input);
    output = redact_bearer(&output);
    output = redact_url_userinfo(&output);
    output = redact_prefixed_tokens(&output);
    output = redact_jwts(&output);
    truncate(&output, 4_096)
}

fn redact_key_values(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let bytes = input.as_bytes();
    let lower_bytes = lower.as_bytes();
    let mut output = String::with_capacity(input.len());
    let mut copied_to = 0usize;
    let mut search_from = 0usize;

    while search_from < lower_bytes.len() {
        let Some((key_start, key)) = find_next_key(&lower, search_from) else {
            break;
        };
        let key_end = key_start + key.len();
        let mut probe = key_end;
        let probe_limit = (key_end + 12).min(bytes.len());
        while probe < probe_limit && !matches!(bytes[probe], b'=' | b':') {
            probe += 1;
        }
        let has_separator = probe < probe_limit;
        let mut cursor = if has_separator { probe + 1 } else { key_end };
        let is_dashed = key.starts_with('-');
        if has_separator {
            while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t' | b'\\') {
                cursor += 1;
            }
        } else if is_dashed {
            while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t') {
                cursor += 1;
            }
            if cursor >= bytes.len() {
                search_from = key_end;
                continue;
            }
        } else {
            search_from = key_end;
            continue;
        }

        // Quoted value, including escaped JSON-style \" sequences.
        let quote_position =
            if cursor < bytes.len() && (bytes[cursor] == b'"' || bytes[cursor] == b'\'') {
                Some((cursor, false))
            } else if cursor + 1 < bytes.len()
                && bytes[cursor] == b'\\'
                && (bytes[cursor + 1] == b'"' || bytes[cursor + 1] == b'\'')
            {
                Some((cursor + 1, true))
            } else {
                None
            };

        if let Some((quote_at, escaped)) = quote_position {
            let quote = bytes[quote_at];
            let value_start = cursor;
            let mut value_end = quote_at + 1;
            while value_end < bytes.len() {
                if escaped && bytes[value_end] == b'\\' {
                    value_end += 1;
                    if value_end < bytes.len() {
                        value_end += 1;
                    }
                    continue;
                }
                if bytes[value_end] == quote {
                    break;
                }
                value_end += 1;
            }
            if value_end >= bytes.len() {
                value_end = bytes.len();
            } else {
                value_end += 1;
            }
            output.push_str(&input[copied_to..value_start]);
            output.push_str("[REDACTED]");
            copied_to = value_end;
            search_from = value_end;
            continue;
        }

        let value_start = cursor;
        let mut value_end = cursor;
        let is_header = key.ends_with("authorization") || key == "cookie" || key == "set-cookie";
        while value_end < bytes.len() {
            let byte = bytes[value_end];
            if byte.is_ascii_whitespace()
                || matches!(byte, b'&' | b';' | b',' | b')' | b']' | b'}' | b'"' | b'\'')
            {
                break;
            }
            if is_header && byte == b'=' {
                // Authorization headers can contain base64 padding.
            }
            value_end += 1;
        }
        if is_header {
            // Redact any remaining header value until a shell boundary.
            while value_end < bytes.len()
                && !matches!(bytes[value_end], b'&' | b';' | b'"' | b'\'' | b'\n' | b'\r')
            {
                value_end += 1;
            }
        }
        if value_end > value_start {
            output.push_str(&input[copied_to..value_start]);
            output.push_str("[REDACTED]");
            copied_to = value_end;
            search_from = value_end;
        } else {
            search_from = key_end;
        }
    }

    output.push_str(&input[copied_to..]);
    output
}

fn find_next_key(lower: &str, from: usize) -> Option<(usize, &'static str)> {
    let bytes = lower.as_bytes();
    let mut best: Option<(usize, &'static str)> = None;
    for key in SENSITIVE_KEYS.iter().chain(DASH_KEYS.iter()) {
        let key_bytes = key.as_bytes();
        if key_bytes.len() > bytes.len().saturating_sub(from) {
            continue;
        }
        let mut index = from;
        while index + key_bytes.len() <= bytes.len() {
            if &bytes[index..index + key_bytes.len()] == key_bytes {
                // Avoid matching part of a larger identifier.
                let before_ok = index == 0
                    || !matches!(
                        bytes[index - 1],
                        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_' | b'-'
                    )
                    || key.starts_with('-');
                let after = index + key_bytes.len();
                let after_ok = after >= bytes.len()
                    || !matches!(
                        bytes[after],
                        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_'
                    );
                if before_ok && after_ok && best.is_none_or(|(best_index, _)| index < best_index) {
                    best = Some((index, *key));
                }
                index += 1;
            } else {
                index += 1;
            }
        }
    }
    best
}

fn redact_bearer(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let mut output = String::with_capacity(input.len());
    let mut cursor = 0usize;
    while let Some(relative) = lower[cursor..].find("bearer ") {
        let start = cursor + relative;
        let value_start = start + "bearer ".len();
        let mut value_end = value_start;
        let bytes = input.as_bytes();
        while value_end < bytes.len()
            && !bytes[value_end].is_ascii_whitespace()
            && !matches!(bytes[value_end], b'"' | b'\'' | b'&' | b';' | b',')
        {
            value_end += 1;
        }
        output.push_str(&input[cursor..value_start]);
        output.push_str("[REDACTED]");
        cursor = value_end;
    }
    output.push_str(&input[cursor..]);
    output
}

fn redact_url_userinfo(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut cursor = 0;
    while cursor < bytes.len() {
        if let Some(relative) = input[cursor..].find("://") {
            let scheme_end = cursor + relative;
            let after_scheme = scheme_end + 3;
            if let Some(at_relative) = input[after_scheme..].find('@') {
                let at = after_scheme + at_relative;
                let boundary = input[after_scheme..at]
                    .find(&['/', ' ', '"'][..])
                    .map(|offset| after_scheme + offset);
                if boundary.is_none() && input[after_scheme..at].contains(':') {
                    output.push_str(&input[cursor..after_scheme]);
                    output.push_str("[REDACTED]@");
                    cursor = at + 1;
                    continue;
                }
            }
        }
        output.push_str(&input[cursor..]);
        break;
    }
    if cursor >= bytes.len() {
        return output;
    }
    // The loop above handles at most one userinfo; repeat for multiple URLs.
    redact_url_userinfo_once(&output)
}

fn redact_url_userinfo_once(input: &str) -> String {
    if let Some(scheme) = input.find("://") {
        let after_scheme = scheme + 3;
        if let Some(at_relative) = input[after_scheme..].find('@') {
            let at = after_scheme + at_relative;
            let has_colon = input[after_scheme..at].contains(':');
            let has_boundary = input[after_scheme..at]
                .chars()
                .any(|c| c == '/' || c.is_whitespace());
            if has_colon && !has_boundary {
                return format!("{}[REDACTED]@{}", &input[..after_scheme], &input[at + 1..]);
            }
        }
    }
    input.to_string()
}

fn redact_prefixed_tokens(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut cursor = 0usize;
    while cursor < bytes.len() {
        let mut matched = false;
        for prefix in TOKEN_PREFIXES {
            if input[cursor..].starts_with(prefix) {
                let start = cursor;
                let mut end = cursor + prefix.len();
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric()
                        || matches!(bytes[end], b'_' | b'-' | b'.'))
                {
                    end += 1;
                }
                let token_len = end - start;
                let minimum = if *prefix == "AKIA" || *prefix == "ASIA" {
                    20
                } else {
                    prefix.len() + 12
                };
                if token_len >= minimum {
                    output.push_str(&input[cursor..start]);
                    output.push_str("[REDACTED]");
                    cursor = end;
                    matched = true;
                    break;
                }
            }
        }
        if matched {
            continue;
        }
        let ch = input[cursor..].chars().next().unwrap_or(' ');
        output.push(ch);
        cursor += ch.len_utf8();
    }
    output.push_str(&input[cursor.min(input.len())..]);
    output
}

fn redact_jwts(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut cursor = 0usize;
    let bytes = input.as_bytes();
    while cursor < bytes.len() {
        if bytes[cursor].is_ascii_alphanumeric() {
            let start = cursor;
            let mut end = cursor;
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric() || matches!(bytes[end], b'_' | b'-' | b'.'))
            {
                end += 1;
            }
            let candidate = &input[start..end];
            if candidate.matches('.').count() == 2
                && candidate.len() >= 40
                && candidate.split('.').all(|part| {
                    part.len() >= 8
                        && part
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                })
            {
                output.push_str(&input[cursor..start]);
                output.push_str("[REDACTED]");
                cursor = end;
                continue;
            }
        }
        let ch = input[cursor..].chars().next().unwrap_or(' ');
        output.push(ch);
        cursor += ch.len_utf8();
    }
    output
}

pub fn truncate(input: &str, max_chars: usize) -> String {
    if input.chars().count() <= max_chars {
        return input.to_string();
    }
    let mut result: String = input.chars().take(max_chars).collect();
    result.push('…');
    result
}

pub fn looks_like_redacted(value: &str) -> bool {
    value.contains("[REDACTED]")
}

#[cfg(test)]
mod tests;
