//! One place to get a `reqwest::ClientBuilder` from.
//!
//! By default this is just `reqwest::Client::builder()`. An application can install its own
//! builder once at startup, for example to pick a different TLS configuration, and every HTTP
//! client Helios creates afterwards (consensus RPC, execution RPC, checkpoint fallback) uses it.

use std::sync::OnceLock;

type Hook = Box<dyn Fn() -> reqwest::ClientBuilder + Send + Sync>;

static HOOK: OnceLock<Hook> = OnceLock::new();

/// Returned by [`set_client_builder`] when a builder was already installed.
#[derive(Debug, thiserror::Error)]
#[error("an HTTP client builder is already installed")]
pub struct AlreadySet;

/// Installs `hook` as the source of HTTP client builders. Can only be done once per process,
/// and should happen before any client is built.
pub fn set_client_builder(
    hook: impl Fn() -> reqwest::ClientBuilder + Send + Sync + 'static,
) -> Result<(), AlreadySet> {
    HOOK.set(Box::new(hook)).map_err(|_| AlreadySet)
}

/// Whether [`set_client_builder`] has been called.
pub fn has_custom_client_builder() -> bool {
    HOOK.get().is_some()
}

/// A fresh client builder, from the installed hook if there is one.
pub fn client_builder() -> reqwest::ClientBuilder {
    match HOOK.get() {
        Some(hook) => hook(),
        None => reqwest::Client::builder(),
    }
}
