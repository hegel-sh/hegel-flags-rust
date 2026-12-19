//! All sources use the same synchronous evaluation path.
use crate::{store::RulesetStore, *};
use hegel_flags_eval::{Evaluation, FlagKey, FlagKind};
/// Shared, thread-safe client. Clones share one snapshot and poller.
#[derive(Clone, Default)]
pub struct Client {
    pub(crate) store: RulesetStore,
    #[cfg(feature = "http")]
    pub(crate) poller: Option<std::sync::Arc<crate::http::Poller>>,
}
macro_rules! accessor {
    ($plain:ident,$detail:ident,$kind:ident,$arg:ty,$result:ty,$convert:expr) => {
        #[doc=concat!("Evaluate a ",stringify!($kind)," flag or return the supplied default.")]
        pub fn $plain(&self, key: &str, ctx: &Context, fallback: $arg) -> $result {
            self.$detail(key, ctx, fallback).value
        }
        #[doc=concat!("Evaluate a ",stringify!($kind)," flag and explain the result.")]
        pub fn $detail(
            &self,
            key: &str,
            ctx: &Context,
            fallback: $arg,
        ) -> EvaluationDetail<$result> {
            EvaluationDetail::typed(
                self.evaluate(key, ctx, FlagKind::$kind),
                fallback.into(),
                $convert,
            )
        }
    };
}
impl Client {
    /// Always use the caller's fallback without starting a runtime.
    pub fn offline() -> Self {
        Self::default()
    }
    /// Subscribe to a mutable local test source.
    pub fn from_test_data(data: &TestData) -> Self {
        Self::local(data.store.clone())
    }
    fn local(store: RulesetStore) -> Self {
        Self {
            store,
            #[cfg(feature = "http")]
            poller: None,
        }
    }
    /// Load one v1 snapshot. There is no background file watcher.
    #[cfg(feature = "json")]
    pub fn from_ruleset_file(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let set = hegel_flags_eval::Ruleset::from_json(&std::fs::read(path)?)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let store = RulesetStore::default();
        store.replace(set);
        Ok(Self::local(store))
    }
    /// Check readiness without waiting.
    pub fn readiness(&self) -> Readiness {
        self.store.status()
    }
    fn evaluate(&self, key: &str, ctx: &Context, kind: FlagKind) -> Evaluation {
        #[cfg(feature = "http")]
        if let Some(p) = &self.poller {
            p.refresh_if_stale(&self.store)
        }
        let Some(set) = self.store.snapshot() else {
            return Evaluation::error(ErrorKind::NotReady);
        };
        let Ok(key) = FlagKey::new(key) else {
            return Evaluation::error(ErrorKind::FlagNotFound);
        };
        if set.kind(&key).is_some_and(|k| k != kind) {
            return Evaluation::error(ErrorKind::WrongType);
        }
        set.evaluate(&key, ctx)
    }
    accessor!(
        bool_variation,
        bool_variation_detail,
        Boolean,
        bool,
        bool,
        |v| if let Value::Bool(b) = v {
            Some(b)
        } else {
            None
        }
    );
    accessor!(
        number_variation,
        number_variation_detail,
        Number,
        f64,
        f64,
        |v| if let Value::Number(n) = v {
            Some(n)
        } else {
            None
        }
    );
    accessor!(
        string_variation,
        string_variation_detail,
        String,
        impl Into<String>,
        String,
        |v| if let Value::String(s) = v {
            Some(s)
        } else {
            None
        }
    );
    accessor!(
        json_variation,
        json_variation_detail,
        Json,
        Value,
        Value,
        Some
    );
}
