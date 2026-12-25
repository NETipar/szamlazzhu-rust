//! The szamlazz.hu session id, kept between requests so the Számla Agent need not sign in for
//! each of them.

use std::fmt::Write as _;

use laravel::cache;
use laravel::http::client::Response;
use laravel::time::ExactDuration;
use sha2::{Digest, Sha256};

use crate::{SessionDriver, SzamlazzhuConfig};

/// The cookie szamlazz.hu keeps its session in.
const COOKIE: &str = "JSESSIONID";

/// A cache that fails never fails a request: szamlazz.hu only starts a new session, and once it has
/// answered, the document exists, so an error would hide its number.
#[derive(Debug, Clone)]
pub(crate) struct Session {
    driver: SessionDriver,
    cache_store: Option<String>,
    key: String,
    ttl: ExactDuration,
}

impl Session {
    /// The session of the account the API key belongs to. The cache key holds the key's SHA-256
    /// hash, never the key itself.
    pub(crate) fn new(config: &SzamlazzhuConfig) -> Self {
        let mut key = config.session_cache_prefix.clone();

        for byte in Sha256::digest(config.api_key.as_bytes()) {
            write!(key, "{byte:02x}").expect("writing to a String cannot fail");
        }

        Self {
            driver: config.session_driver,
            cache_store: config.session_cache_store.clone(),
            key,
            ttl: config.session_ttl,
        }
    }

    /// The `Cookie` header that continues the kept session, if there is one.
    pub(crate) async fn cookie(&self) -> Option<String> {
        if self.driver == SessionDriver::Null {
            return None;
        }

        match self.read().await {
            Ok(id) => id.map(|id| format!("{COOKIE}={id}")),
            Err(error) => {
                tracing::warn!(%error, "The szamlazz.hu session id could not be read from the cache");

                None
            }
        }
    }

    /// Keeps the session id the response sets, if it sets one.
    pub(crate) async fn remember(&self, response: &Response) {
        if self.driver == SessionDriver::Null {
            return;
        }

        let Some(id) = session_id(response) else {
            return;
        };

        match self.write(&id).await {
            Ok(()) => tracing::debug!("Kept the szamlazz.hu session id"),
            Err(error) => {
                let mut error = error.to_string();

                // A driver's error may quote the value it could not write.
                if !id.is_empty() {
                    error = error.replace(&id, "***");
                }

                tracing::warn!(%error, "The szamlazz.hu session id could not be kept in the cache");
            }
        }
    }

    async fn read(&self) -> laravel::Result<Option<String>> {
        match &self.cache_store {
            Some(store) => cache::store(store)?.get(&self.key).await,
            None => cache::get(&self.key).await,
        }
    }

    async fn write(&self, id: &str) -> laravel::Result<()> {
        match &self.cache_store {
            Some(store) => cache::store(store)?.put(&self.key, id, self.ttl).await,
            None => cache::put(&self.key, id, self.ttl).await,
        }
    }
}

/// The session id among the response's `Set-Cookie` headers.
fn session_id(response: &Response) -> Option<String> {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|cookie| cookie.to_str().ok())
        .filter_map(|cookie| cookie.split(';').next())
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| name.trim() == COOKIE)
        .map(|(_, id)| id.trim().to_owned())
}
