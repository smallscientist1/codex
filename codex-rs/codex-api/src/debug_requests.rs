use codex_client::Request;
use codex_client::RequestBody;
use serde_json::Value;
use std::fmt::Display;

const TRAFFIC_ENV_NAME: &str = "CODEX_DEBUG_API";
const REQUESTS_ENV_NAME: &str = "CODEX_DEBUG_API_REQUESTS";
const RESPONSES_ENV_NAME: &str = "CODEX_DEBUG_API_RESPONSES";

fn env_enabled(name: &str) -> bool {
    match std::env::var(name) {
        Ok(value) => {
            let value = value.trim();
            !value.is_empty()
                && !value.eq_ignore_ascii_case("0")
                && !value.eq_ignore_ascii_case("false")
                && !value.eq_ignore_ascii_case("off")
                && !value.eq_ignore_ascii_case("no")
        }
        Err(_) => false,
    }
}

fn requests_enabled() -> bool {
    env_enabled(TRAFFIC_ENV_NAME) || env_enabled(REQUESTS_ENV_NAME)
}

fn responses_enabled() -> bool {
    env_enabled(TRAFFIC_ENV_NAME)
        || env_enabled(RESPONSES_ENV_NAME)
        || env_enabled(REQUESTS_ENV_NAME)
}

pub(crate) fn log_codex_client_request(request: &Request) {
    if !requests_enabled() {
        return;
    }

    match request.body.as_ref() {
        Some(RequestBody::Json(body)) => {
            log_request_parts(&request.method, &request.url, Some(body), None);
        }
        Some(RequestBody::Raw(body)) => {
            log_request_parts(
                &request.method,
                &request.url,
                None,
                Some(format!("<raw body: {} bytes>", body.len())),
            );
        }
        None => {
            log_request_parts(&request.method, &request.url, None, None);
        }
    }
}

pub(crate) fn log_json_request(method: impl Display, target: impl Display, body: Option<&Value>) {
    if requests_enabled() {
        log_request_parts(method, target, body, None);
    }
}

pub(crate) fn log_raw_request(
    method: impl Display,
    target: impl Display,
    body_description: impl Display,
) {
    if requests_enabled() {
        log_request_parts(method, target, None, Some(body_description.to_string()));
    }
}

pub(crate) fn log_http_response(
    method: impl Display,
    target: impl Display,
    status: impl Display,
    body: &[u8],
) {
    if !responses_enabled() {
        return;
    }

    eprintln!("--- CODEX API RESPONSE ---");
    eprintln!("{method} {target}");
    eprintln!("status: {status}");
    log_response_body(body);
    eprintln!("--- END CODEX API RESPONSE ---");
}

pub(crate) fn log_text_response(source: impl Display, text: impl AsRef<str>) {
    if !responses_enabled() {
        return;
    }

    eprintln!("--- CODEX API RESPONSE ---");
    eprintln!("{source}");
    eprintln!("{}", text.as_ref());
    eprintln!("--- END CODEX API RESPONSE ---");
}

fn log_request_parts(
    method: impl Display,
    target: impl Display,
    body: Option<&Value>,
    raw_body_description: Option<String>,
) {
    eprintln!("--- CODEX API REQUEST ---");
    eprintln!("{method} {target}");
    match body {
        Some(body) => match serde_json::to_string_pretty(body) {
            Ok(text) => eprintln!("{text}"),
            Err(err) => eprintln!("<failed to format JSON body: {err}>"),
        },
        None => match raw_body_description {
            Some(description) => eprintln!("{description}"),
            None => eprintln!("<no body>"),
        },
    }
    eprintln!("--- END CODEX API REQUEST ---");
}

fn log_response_body(body: &[u8]) {
    if body.is_empty() {
        eprintln!("<empty body>");
        return;
    }

    if let Ok(value) = serde_json::from_slice::<Value>(body) {
        match serde_json::to_string_pretty(&value) {
            Ok(text) => eprintln!("{text}"),
            Err(err) => eprintln!("<failed to format JSON body: {err}>"),
        }
        return;
    }

    match std::str::from_utf8(body) {
        Ok(text) => eprintln!("{text}"),
        Err(_) => eprintln!("<binary body: {} bytes>", body.len()),
    }
}
