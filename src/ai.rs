//! The smallest possible OpenAI-compatible client: enough to check that a provider's address,
//! API key and model can answer a request. The call blocks; the interface runs it on a background
//! thread and wakes itself when the answer arrives.

use std::time::{Duration, Instant};

/// What a connectivity test found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The service accepted the request. `status` is its HTTP status and `millis` the round trip.
    Success { status: u16, millis: u128 },
    /// The request could not be made or the service refused it, with a readable reason.
    Failure(String),
}

/// The chat-completions endpoint for a base URL such as `https://aigw.telecomjs.com/v1`. A URL
/// that already ends in `/chat/completions` is used as it is.
pub fn chat_endpoint(api_url: &str) -> String {
    let base = api_url.trim().trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        base.to_string()
    } else {
        format!("{base}/chat/completions")
    }
}

/// Sends one tiny chat completion request and reports whether it succeeded. Blocking.
///
/// The request asks for a single "ping" with a small token budget; whether the model has anything
/// to say does not matter, only that the service accepts the address, key and model.
pub fn test_connection(api_url: &str, api_key: &str, model: &str) -> Outcome {
    let url = chat_endpoint(api_url);
    let body = serde_json::json!({
        "model": model.trim(),
        "messages": [{ "role": "user", "content": "ping" }],
        "max_tokens": 8,
        "stream": false
    })
    .to_string();
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build();
    let started = Instant::now();
    let mut request = agent
        .post(&url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json");
    let key = api_key.trim();
    if !key.is_empty() {
        request = request.set("Authorization", &format!("Bearer {key}"));
    }
    let response = request.send_string(&body);
    let millis = started.elapsed().as_millis();
    let (status, text) = match response {
        Ok(response) => (
            response.status(),
            response.into_string().unwrap_or_default(),
        ),
        Err(ureq::Error::Status(status, response)) => {
            (status, response.into_string().unwrap_or_default())
        }
        Err(ureq::Error::Transport(error)) => {
            return Outcome::Failure(clean_transport_error(&error.to_string()));
        }
    };
    let json: Option<serde_json::Value> = serde_json::from_str(&text).ok();
    if (200..300).contains(&status) {
        // Some gateways answer 200 with an error object instead of a completion.
        if let Some(message) = json.as_ref().and_then(error_message) {
            return Outcome::Failure(message);
        }
        Outcome::Success { status, millis }
    } else {
        let detail = json
            .as_ref()
            .and_then(error_message)
            .unwrap_or_else(|| summarize(&text));
        Outcome::Failure(if detail.is_empty() {
            format!("HTTP {status}")
        } else {
            format!("HTTP {status} · {detail}")
        })
    }
}

/// Asks the model to answer `prompt` and returns its reply text. Blocking.
///
/// Used by plugins such as the AI daily report: the prompt carries the work record and asks for
/// a short report. Network and protocol failures come back as readable messages.
pub fn complete(
    api_url: &str,
    api_key: &str,
    model: &str,
    system: &str,
    prompt: &str,
) -> Result<String, String> {
    let url = chat_endpoint(api_url);
    let body = serde_json::json!({
        "model": model.trim(),
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": prompt },
        ],
        "max_tokens": 1200,
        "temperature": 0.3,
        "stream": false
    })
    .to_string();
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(90))
        .build();
    let mut request = agent
        .post(&url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json");
    let key = api_key.trim();
    if !key.is_empty() {
        request = request.set("Authorization", &format!("Bearer {key}"));
    }
    let (status, text) = match request.send_string(&body) {
        Ok(response) => (
            response.status(),
            response.into_string().unwrap_or_default(),
        ),
        Err(ureq::Error::Status(status, response)) => {
            (status, response.into_string().unwrap_or_default())
        }
        Err(ureq::Error::Transport(error)) => {
            return Err(clean_transport_error(&error.to_string()));
        }
    };
    let json: Option<serde_json::Value> = serde_json::from_str(&text).ok();
    if !(200..300).contains(&status) {
        let detail = json
            .as_ref()
            .and_then(error_message)
            .unwrap_or_else(|| summarize(&text));
        return Err(if detail.is_empty() {
            format!("HTTP {status}")
        } else {
            format!("HTTP {status} · {detail}")
        });
    }
    if let Some(message) = json.as_ref().and_then(error_message) {
        return Err(message);
    }
    let content = json
        .as_ref()
        .and_then(|json| {
            json.get("choices")
                .and_then(|choices| choices.get(0))
                .and_then(|choice| choice.get("message"))
                .and_then(|message| message.get("content"))
                .and_then(|content| content.as_str())
        })
        .map(str::trim)
        .filter(|content| !content.is_empty())
        .ok_or_else(|| "the model returned no text".to_string())?;
    Ok(content.to_string())
}

/// The readable error inside an OpenAI-style response, if there is one.
fn error_message(json: &serde_json::Value) -> Option<String> {
    let error = json.get("error")?;
    if let Some(text) = error.as_str() {
        return (!text.trim().is_empty()).then(|| text.trim().to_string());
    }
    let message = error
        .get("message")
        .and_then(|value| value.as_str())
        .or_else(|| json.get("message").and_then(|value| value.as_str()))?;
    (!message.trim().is_empty()).then(|| message.trim().to_string())
}

/// A short, single-line excerpt of a response that was not JSON.
fn summarize(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let short: String = line.chars().take(140).collect();
    if line.chars().count() > 140 {
        short + "…"
    } else {
        short
    }
}

/// Drops the noisy prefix ureq adds to transport errors.
fn clean_transport_error(message: &str) -> String {
    message
        .trim()
        .trim_start_matches("error sending request for url (")
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches(')')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc::channel;
    use std::thread;

    /// Starts a one-shot HTTP server on a free local port that answers every request with
    /// `status` and `body`, and returns the base URL and the request it received.
    fn mock(status: u16, body: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buffer = [0u8; 1024];
            let mut content_length = 0usize;
            let mut header_end = None;
            loop {
                let read = stream.read(&mut buffer).unwrap_or(0);
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buffer[..read]);
                if header_end.is_none()
                    && let Some(at) = request.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    header_end = Some(at + 4);
                    let headers = String::from_utf8_lossy(&request[..at]).to_lowercase();
                    for line in headers.lines() {
                        if let Some(value) = line.strip_prefix("content-length:") {
                            content_length = value.trim().parse().unwrap_or(0);
                        }
                    }
                }
                if let Some(end) = header_end
                    && request.len() >= end + content_length
                {
                    break;
                }
            }
            let mut response = format!(
                "HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            if status == 204 {
                response = "HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n".into();
            }
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
            String::from_utf8_lossy(&request).into_owned()
        });
        (format!("http://127.0.0.1:{port}/v1"), handle)
    }

    #[test]
    fn endpoints_are_joined_once() {
        assert_eq!(
            chat_endpoint("https://aigw.telecomjs.com/v1"),
            "https://aigw.telecomjs.com/v1/chat/completions"
        );
        assert_eq!(
            chat_endpoint(" https://aigw.telecomjs.com/v1/ "),
            "https://aigw.telecomjs.com/v1/chat/completions"
        );
        assert_eq!(
            chat_endpoint("https://aigw.telecomjs.com/v1/chat/completions"),
            "https://aigw.telecomjs.com/v1/chat/completions"
        );
    }

    #[test]
    fn a_successful_completion_reports_status_and_latency() {
        let (url, server) = mock(
            200,
            r#"{"id":"x","choices":[{"index":0,"message":{"role":"assistant","content":"pong"}}]}"#,
        );
        let outcome = test_connection(&url, "sk-test-key", "deepseek-v4.1-flash-new");
        let request = server.join().unwrap();
        assert!(
            matches!(outcome, Outcome::Success { status: 200, .. }),
            "{outcome:?}"
        );
        assert!(
            request.starts_with("POST /v1/chat/completions "),
            "{request}"
        );
        assert!(
            request
                .to_lowercase()
                .contains("authorization: bearer sk-test-key")
        );
        assert!(request.contains(r#""model":"deepseek-v4.1-flash-new""#));
        assert!(request.contains(r#""stream":false"#));
    }

    #[test]
    fn an_empty_key_sends_no_authorization_header() {
        let (url, server) = mock(200, r#"{"choices":[]}"#);
        let outcome = test_connection(&url, "", "local-model");
        let request = server.join().unwrap();
        assert!(matches!(outcome, Outcome::Success { .. }));
        assert!(!request.to_lowercase().contains("authorization"));
    }

    #[test]
    fn an_error_response_reports_the_service_message() {
        let (url, server) = mock(
            401,
            r#"{"error":{"message":"Incorrect API key provided","type":"invalid_request_error"}}"#,
        );
        let outcome = test_connection(&url, "sk-wrong", "m");
        let _ = server.join().unwrap();
        assert_eq!(
            outcome,
            Outcome::Failure("HTTP 401 · Incorrect API key provided".into())
        );
    }

    #[test]
    fn a_200_with_an_error_object_is_a_failure() {
        let (url, server) = mock(200, r#"{"error":{"message":"model not found"}}"#);
        let outcome = test_connection(&url, "k", "missing-model");
        let _ = server.join().unwrap();
        assert_eq!(outcome, Outcome::Failure("model not found".into()));
    }

    #[test]
    fn a_non_json_error_keeps_the_status_and_an_excerpt() {
        let (url, server) = mock(502, "Bad Gateway from the proxy");
        let outcome = test_connection(&url, "k", "m");
        let _ = server.join().unwrap();
        assert_eq!(
            outcome,
            Outcome::Failure("HTTP 502 · Bad Gateway from the proxy".into())
        );
    }

    #[test]
    fn an_unreachable_address_is_a_failure_not_a_panic() {
        // Bind a port and drop the listener so nothing answers on it.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        let outcome = test_connection(&format!("http://127.0.0.1:{port}/v1"), "k", "m");
        match outcome {
            Outcome::Failure(message) => assert!(!message.is_empty()),
            other => panic!("expected a failure, got {other:?}"),
        }
        let _ = channel::<()>();
    }
}
