//! Blocking HTTPS client using system + WebPKI roots and TLS error classification.

use std::sync::OnceLock;
use std::time::Duration;

use reqwest::blocking::Client;
use thiserror::Error;

pub const DEFAULT_USER_AGENT: &str = "ThaiW3Setup (+https://github.com/)";

#[derive(Debug, Error)]
pub enum NetError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("HTTP status {0} for {1}")]
    Status(u16, String),
}

fn shared_client() -> &'static Client {
    static CLIENT: OnceLock<Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        Client::builder()
            .user_agent(DEFAULT_USER_AGENT)
            .build()
            .expect("failed to initialize reqwest blocking client")
    })
}

pub fn client() -> &'static Client {
    shared_client()
}

pub fn get_bytes(url: &str, user_agent: &str, timeout_secs: u64) -> Result<Vec<u8>, NetError> {
    let resp = shared_client()
        .get(url)
        .header(reqwest::header::USER_AGENT, user_agent)
        .timeout(Duration::from_secs(timeout_secs))
        .send()?
        .error_for_status()?;
    Ok(resp.bytes()?.to_vec())
}

pub fn is_certificate_error(msg: &str) -> bool {
    let low = msg.to_lowercase();
    low.contains("certificate_verify_failed")
        || low.contains("invalid certificate")
        || low.contains("unknown issuer")
        || low.contains("self signed")
        || low.contains("cert") && low.contains("tls")
}
