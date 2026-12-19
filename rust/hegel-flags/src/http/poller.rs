//! Only the background task owns the credential and transport.
use super::backoff::{retry_after, Backoff};
use crate::{store::RulesetStore, *};
use hegel_flags_eval::Ruleset;
use reqwest::{header, StatusCode, Url};
use std::{
    sync::Arc,
    time::{Duration, SystemTime},
};
use tokio::{
    sync::Notify,
    task::JoinHandle,
    time::{sleep, Instant},
};
const MIN: Duration = Duration::from_secs(10);
/// Client initialization failure.
#[derive(Debug, PartialEq, Eq)]
pub enum BuildError {
    /// Token failed local validation.
    InvalidKey,
    /// HTTPS endpoint required, except on loopback.
    InvalidUrl,
    /// Build inside a Tokio runtime.
    NoRuntime,
    /// HTTP transport initialization failed.
    Transport,
}
impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidKey => "Invalid SDK key",
            Self::InvalidUrl => "Provide an HTTPS API base URL",
            Self::NoRuntime => "Build the client inside a Tokio runtime",
            Self::Transport => "Could not initialize HTTP transport",
        })
    }
}
impl std::error::Error for BuildError {}
/// HTTP client settings. The base URL is required.
pub struct ClientBuilder {
    key: String,
    url: String,
    interval: Duration,
    stale: bool,
}
impl ClientBuilder {
    /// Base API endpoint, including any stage prefix.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
    /// Refresh every 30 seconds by default, with a ten second minimum.
    pub fn poll_interval(mut self, interval: Duration) -> Self {
        self.interval = interval.max(MIN);
        self
    }
    /// Allow evaluations to wake an overdue poller.
    pub fn refresh_when_stale(mut self) -> Self {
        self.stale = true;
        self
    }
    /// Start the first request asynchronously.
    pub fn build(self) -> Result<Client, BuildError> {
        let key = SdkKey::parse(&self.key).map_err(|_| BuildError::InvalidKey)?;
        let url = Url::parse(&format!(
            "{}/sdk/v1/ruleset",
            self.url.trim_end_matches('/')
        ))
        .map_err(|_| BuildError::InvalidUrl)?;
        if url.host_str().is_none()
            || url.query().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
            || !(url.scheme() == "https"
                || url.scheme() == "http"
                    && matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]")))
        {
            return Err(BuildError::InvalidUrl);
        }
        let runtime = tokio::runtime::Handle::try_current().map_err(|_| BuildError::NoRuntime)?;
        let transport = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(MIN)
            .user_agent(concat!("hegel-flags-rust/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| BuildError::Transport)?;
        let store = RulesetStore::default();
        let ready = Arc::new(Notify::new());
        let wake = Arc::new(Notify::new());
        let task = Worker {
            transport,
            key,
            url,
            store: store.clone(),
            ready: ready.clone(),
            wake: wake.clone(),
            interval: self.interval,
            etag: None,
        };
        let handle = runtime.spawn(task.run());
        let poller = Poller {
            ready,
            wake,
            handle,
            stale: self.stale.then_some(self.interval),
        };
        Ok(Client {
            store,
            poller: Some(Arc::new(poller)),
        })
    }
}
pub(crate) struct Poller {
    ready: Arc<Notify>,
    wake: Arc<Notify>,
    handle: JoinHandle<()>,
    stale: Option<Duration>,
}
impl Drop for Poller {
    fn drop(&mut self) {
        self.handle.abort()
    }
}
impl Poller {
    pub fn refresh_if_stale(&self, store: &RulesetStore) {
        if let (Some(limit), Readiness::Ready { fetched_at, .. }) = (self.stale, store.status()) {
            if fetched_at.elapsed().is_ok_and(|age| age >= limit) {
                self.wake.notify_one()
            }
        }
    }
}
impl Client {
    /// Configure a server-side client with an environment credential.
    pub fn builder(key: impl Into<String>) -> ClientBuilder {
        ClientBuilder {
            key: key.into(),
            url: String::new(),
            interval: Duration::from_secs(30),
            stale: false,
        }
    }
    /// Wait at most the supplied duration for a snapshot or refusal.
    pub async fn wait_until_ready(&self, timeout: Duration) -> Readiness {
        if let Some(p) = &self.poller {
            let notified = p.ready.notified();
            if self.readiness() == Readiness::NotReady && !p.handle.is_finished() {
                let _ = tokio::time::timeout(timeout, notified).await;
            }
        }
        self.readiness()
    }
    /// Stop background work for every clone. Cached decisions remain available.
    pub async fn close(&self) {
        if let Some(p) = &self.poller {
            p.handle.abort();
            p.ready.notify_waiters();
            while !p.handle.is_finished() {
                tokio::task::yield_now().await
            }
        }
    }
}
struct Worker {
    transport: reqwest::Client,
    key: SdkKey,
    url: Url,
    store: RulesetStore,
    ready: Arc<Notify>,
    wake: Arc<Notify>,
    interval: Duration,
    etag: Option<header::HeaderValue>,
}
enum Outcome {
    Success,
    Refused,
    Retry(Duration),
}
impl Worker {
    async fn fetch(&mut self) -> Option<Outcome> {
        let mut request = self
            .transport
            .get(self.url.clone())
            .bearer_auth(&self.key.0)
            .header(header::ACCEPT, "application/vnd.hegel.flags.v1+json");
        if let Some(etag) = &self.etag {
            request = request.header(header::IF_NONE_MATCH, etag)
        }
        let mut response = request.send().await.ok()?;
        match response.status() {
            StatusCode::OK => {
                let etag = response.headers().get(header::ETAG).cloned();
                let mut bytes = Vec::new();
                while let Some(chunk) = response.chunk().await.ok()? {
                    if bytes.len() + chunk.len() > 256 * 1024 {
                        return None;
                    }
                    bytes.extend_from_slice(&chunk)
                }
                let set = Ruleset::from_json(&bytes).ok()?;
                if !self.store.replace(set) {
                    return None;
                }
                self.etag = etag;
                Some(Outcome::Success)
            }
            StatusCode::NOT_MODIFIED if self.etag.is_some() => {
                self.store.revalidate();
                Some(Outcome::Success)
            }
            StatusCode::UNAUTHORIZED => Some(Outcome::Refused),
            _ => {
                let delay = response
                    .headers()
                    .get(header::RETRY_AFTER)
                    .and_then(|h| h.to_str().ok())
                    .and_then(|s| retry_after(s, SystemTime::now()))
                    .unwrap_or_default();
                Some(Outcome::Retry(delay))
            }
        }
    }
    async fn run(mut self) {
        let mut backoff = Backoff::new();
        let mut last_log: Option<Instant> = None;
        loop {
            match self.fetch().await.unwrap_or(Outcome::Retry(Duration::ZERO)) {
                Outcome::Refused => {
                    self.store.refuse();
                    self.ready.notify_waiters();
                    tracing::error!("Hegel SDK credential refused");
                    return;
                }
                Outcome::Retry(after) => {
                    if last_log.is_none_or(|t| t.elapsed() >= Duration::from_secs(60)) {
                        tracing::warn!("Hegel ruleset refresh failed");
                        last_log = Some(Instant::now())
                    }
                    sleep(after.max(backoff.next()).max(MIN)).await;
                }
                Outcome::Success => {
                    self.ready.notify_waiters();
                    backoff.reset();
                    tokio::select! {
                        _ = sleep(self.interval) => {},
                        _ = self.wake.notified() => {
                            // Discard any stale wake queued during the previous fetch.
                            if let Readiness::Ready { fetched_at, .. } = self.store.status() {
                                let age = fetched_at.elapsed().unwrap_or_default();
                                sleep(self.interval.saturating_sub(age)).await;
                            }
                        }
                    }
                }
            }
        }
    }
}
