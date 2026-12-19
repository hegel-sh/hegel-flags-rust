//! Readers clone a snapshot under a short lock. No network work holds it.
use hegel_flags_eval::{Ruleset, RulesetVersion};
use std::{
    sync::{Arc, RwLock},
    time::SystemTime,
};
/// Current source state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Readiness {
    /// No local configuration.
    #[default]
    NotReady,
    /// Local configuration available.
    Ready {
        /// Latest accepted revision.
        version: RulesetVersion,
        /// Last successful fetch or revalidation.
        fetched_at: SystemTime,
    },
    /// Credential rejected. The last snapshot remains usable.
    Refused,
}
#[derive(Default)]
struct State {
    snapshot: Option<Arc<Ruleset>>,
    status: Readiness,
}
#[derive(Clone, Default)]
pub(crate) struct RulesetStore(Arc<RwLock<State>>);
impl RulesetStore {
    pub fn snapshot(&self) -> Option<Arc<Ruleset>> {
        self.0
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot
            .clone()
    }
    pub fn status(&self) -> Readiness {
        self.0.read().unwrap_or_else(|e| e.into_inner()).status
    }
    pub fn replace(&self, set: Ruleset) -> bool {
        let mut state = self.0.write().unwrap_or_else(|e| e.into_inner());
        if state
            .snapshot
            .as_ref()
            .is_some_and(|s| s.version() > set.version() || s.environment() != set.environment())
        {
            return false;
        }
        state.status = Readiness::Ready {
            version: set.version(),
            fetched_at: SystemTime::now(),
        };
        state.snapshot = Some(Arc::new(set));
        true
    }
    #[cfg(feature = "http")]
    pub fn revalidate(&self) {
        let mut state = self.0.write().unwrap_or_else(|e| e.into_inner());
        if let Readiness::Ready { fetched_at, .. } = &mut state.status {
            *fetched_at = SystemTime::now()
        }
    }
    #[cfg(feature = "http")]
    pub fn refuse(&self) {
        self.0.write().unwrap_or_else(|e| e.into_inner()).status = Readiness::Refused
    }
}
#[test]
fn older_snapshots_cannot_replace_newer_ones_even_after_poisoning() {
    let store = RulesetStore::default();
    let set = |v| {
        Ruleset::new(
            hegel_flags_eval::EnvironmentKey::new("test").unwrap(),
            RulesetVersion(v),
            [],
        )
    };
    store.replace(set(2));
    let _ = std::panic::catch_unwind(|| {
        let _guard = store.0.write().unwrap();
        panic!()
    });
    assert!(!store.replace(set(1)));
    assert_eq!(store.snapshot().unwrap().version().0, 2)
}
