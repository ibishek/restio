//! Redact copies at disclosure boundaries. Never edit the live request or collections file.
use crate::error::AppError;
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

const MASK: &str = "[REDACTED]";
static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:bearer|basic|token)\s+)?\{\{\s*[a-z0-9_.-]+\s*\}\}$").unwrap()
});
static USERINFO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^((?:[a-zA-Z][a-zA-Z0-9+.-]*:)?//)([^/?#]*)@").unwrap());

fn sensitive(key: &str) -> bool {
    let key: String = key
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    [
        "authorization",
        "cookie",
        "apikey",
        "password",
        "passwd",
        "token",
        "secret",
        "privatekey",
        "accesskey",
        "sessionid",
        "signature",
        "credential",
        "passphrase",
        "subscriptionkey",
    ]
    .iter()
    .any(|part| key.contains(part))
        || matches!(
            key.as_str(),
            "key" | "pwd" | "auth" | "session" | "sig" | "jwt"
        )
}

fn literal(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty() && text != MASK && !REFERENCE.is_match(text)
}

fn mask(value: &mut Value) {
    if !value.is_null() && value.as_str().is_none_or(literal) {
        *value = Value::String(MASK.into());
    }
}

fn sanitize_url(url: &str) -> String {
    // Preserve template syntax and original encoding for non-sensitive query values.
    let mut result = USERINFO
        .replace(url, |caps: &regex::Captures<'_>| {
            if caps[2].split(':').any(literal) {
                format!("{}{MASK}@", &caps[1])
            } else {
                caps[0].to_string()
            }
        })
        .into_owned();
    let Some(index) = result.find(['?', '#']) else {
        return result;
    };
    let tail = result.split_off(index);
    result.push(tail.as_bytes()[0] as char);
    for part in tail[1..].split_inclusive(['&', '#', '?', ';']) {
        let pair = part.trim_end_matches(['&', '#', '?', ';']);
        if let Some((key, raw)) = pair.split_once('=') {
            if let Some((decoded, value)) = url::form_urlencoded::parse(pair.as_bytes()).next() {
                if sensitive(&decoded) && literal(&value) && !raw.is_empty() {
                    result.push_str(key);
                    result.push('=');
                    result.push_str(MASK);
                    result.push_str(&part[pair.len()..]);
                    continue;
                }
            }
        }
        result.push_str(part);
    }
    result
}

fn json_fields(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(json_fields),
        Value::Object(map) => {
            for (k, v) in map {
                if sensitive(k) {
                    mask(v);
                } else {
                    json_fields(v);
                }
            }
        }
        _ => {}
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Purpose {
    History,
    Export,
    Git,
}

fn sanitize(value: &mut Value, purpose: Purpose) {
    if let Some(items) = value.as_array_mut() {
        for item in items {
            sanitize(item, purpose);
        }
        return;
    }
    if !value.is_object() {
        return;
    }
    for field in ["requests", "folders", "savedResponses", "request", "steps"] {
        if let Some(child) = value.get_mut(field) {
            sanitize(child, purpose);
        }
    }
    for path in [
        "/auth/bearer/token",
        "/auth/basic/password",
        "/auth/apiKey/value",
    ] {
        if let Some(secret) = value.pointer_mut(path) {
            mask(secret);
        }
    }
    for field in ["url", "baseUrl", "urlPrefix", "name", "requestName"] {
        if let Some(Value::String(text)) = value.get_mut(field) {
            *text = sanitize_url(text);
        }
    }
    for field in ["params", "headers", "formFields", "multipart", "variables"] {
        if let Some(rows) = value.get_mut(field).and_then(Value::as_array_mut) {
            for row in rows {
                if row
                    .get("key")
                    .and_then(Value::as_str)
                    .is_some_and(sensitive)
                {
                    if let Some(v) = row.get_mut("value") {
                        mask(v);
                    }
                }
                if purpose != Purpose::Git {
                    if let Some(path) = row.get_mut("filePath") {
                        *path = Value::String(String::new());
                    }
                }
            }
        }
    }
    if let Some(headers) = value.get_mut("headers").and_then(Value::as_object_mut) {
        for (key, val) in headers {
            if sensitive(key) {
                mask(val);
            }
        }
    }
    if let Some(Value::String(body)) = value.get_mut("body") {
        if let Ok(mut parsed) = serde_json::from_str::<Value>(body) {
            if parsed.is_object() || parsed.is_array() {
                let before = parsed.clone();
                json_fields(&mut parsed);
                if parsed != before {
                    *body = parsed.to_string();
                }
            } else if purpose != Purpose::Git && literal(body) {
                *body = MASK.into();
            }
        } else if literal(body)
            && (purpose != Purpose::Git
                || body.split(['&', '\n']).any(|pair| {
                    pair.split_once(['=', ':'])
                        .is_some_and(|(key, v)| sensitive(key) && literal(v))
                }))
        {
            *body = MASK.into();
        }
    }
    if purpose != Purpose::Git {
        for field in ["binaryPath", "preRequestScript", "testScript"] {
            if let Some(v) = value.get_mut(field) {
                *v = Value::String(String::new());
            }
        }
    }
}

pub fn history(entry: &Value) -> Value {
    let mut safe = entry.clone();
    if let Some(req) = safe.get_mut("request") {
        if let Some(saved) = req.get_mut("savedResponses") {
            *saved = Value::Array(vec![]);
        }
        sanitize(req, Purpose::History);
    }
    safe
}

#[tauri::command]
pub fn redact_for_export(mut document: Value) -> Value {
    sanitize(&mut document, Purpose::Export);
    document
}

pub fn check_shared(document: &Value) -> Result<(), AppError> {
    let mut checked = document.clone();
    sanitize(&mut checked, Purpose::Git);
    if checked != *document {
        return Err(AppError::Git("Sharing stopped. Replace literal credentials in auth, headers, URLs, fields and examples with {{variable}} references, then try again.".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn protects_nested_auth_disabled_fields_examples_and_urls() {
        let source = json!({
            "baseUrl":"https://person:private@example.org",
            "auth":{"basic":{"username":"alice","password":"private"}},
            "folders":[{"auth":{"apiKey":{"key":"custom","value":"private"}},
                "requests":[{
                    "url":"{{base}}/login?keep=x%2Fy&api%5Fkey=private#access_token=private",
                    "auth":{"bearer":{"token":"private"}},
                    "params":[{"key":"signature","value":"private"}],
                    "headers":[{"key":"AUTHORIZATION","value":"private","enabled":false}],
                    "formFields":[{"key":"client_secret","value":"private"}],
                    "multipart":[{"key":"x-api-key","value":"private","filePath":"/private"}],
                    "body":r#"{"users":[{"password":"private","role":"admin"}]}"#,
                    "testScript":"private",
                    "savedResponses":[{"headers":{"Set-Cookie":"private"},"body":r#"{"refreshToken":"private"}"#}]
                }]}]
        });
        let safe = redact_for_export(source.clone());
        assert!(!safe.to_string().contains("private"));
        let req = &safe["folders"][0]["requests"][0];
        assert_eq!(
            req["url"],
            "{{base}}/login?keep=x%2Fy&api%5Fkey=[REDACTED]#access_token=[REDACTED]"
        );
        assert!(req["body"].as_str().unwrap().contains("admin"));
        assert_eq!(source["auth"]["basic"]["password"], "private");
        assert_eq!(redact_for_export(safe.clone()), safe);
    }

    #[test]
    fn git_rejects_literals_without_echoing_values_and_allows_templates() {
        for request in [
            json!({"headers":[{"key":"Cookie","value":"private"}]}),
            json!({"auth":{"basic":{"password":"private"}}}),
            json!({"url":"https://example.test?token=private"}),
            json!({"body":"password=private"}),
            json!({"savedResponses":[{"body":r#"{"secret":"private"}"#}]}),
        ] {
            let err = check_shared(&json!([{"requests":[request]}])).unwrap_err();
            assert!(!err.to_string().contains("private"));
        }
        let safe = json!({"auth":{"bearer":{"token":"{{my.token}}"}},"url":"{{base}}/?key={{api_key}}",
            "headers":[{"key":"Authorization","value":"Bearer {{token}}"}],"body":r#"{"password":"{{pwd}}"}"#});
        check_shared(&safe).unwrap();
        assert_eq!(redact_for_export(safe.clone()), safe);
    }
}
