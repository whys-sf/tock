//! A live check of the AI connectivity code against a real service. Not part of the normal test
//! run and never holds credentials itself; pass them through the environment:
//!
//! ```sh
//! TOCK_AI_URL=https://aigw.telecomjs.com/v1 \
//! TOCK_AI_MODEL=deepseek-v4.1-flash-new \
//! TOCK_AI_KEY=sk-… \
//! cargo test --test live_ai -- --ignored --nocapture
//! ```

use tock::ai::{self, Outcome};

#[test]
#[ignore]
fn the_configured_service_answers() {
    let url = std::env::var("TOCK_AI_URL").expect("TOCK_AI_URL");
    let model = std::env::var("TOCK_AI_MODEL").expect("TOCK_AI_MODEL");
    let key = std::env::var("TOCK_AI_KEY").unwrap_or_default();
    match ai::test_connection(&url, &key, &model) {
        Outcome::Success { status, millis } => {
            println!("connected: HTTP {status} in {millis} ms using {model} at {url}");
        }
        Outcome::Failure(message) => panic!("the service did not answer as expected: {message}"),
    }
}
