//! A snapshot isolates unusable flags so healthy neighbours still evaluate.
use crate::*;
use std::collections::BTreeMap;
/// Monotonically increasing environment revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RulesetVersion(pub u64);
/// Independently decoded flag.
#[derive(Clone, Debug, PartialEq)]
pub enum FlagEntry {
    /// Valid targeting.
    Usable(FlagConfig),
    /// Local decoding failure.
    Unusable(ErrorKind),
}
/// Immutable environment snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct Ruleset {
    pub(crate) environment: EnvironmentKey,
    pub(crate) version: RulesetVersion,
    // Preserve unrecognized targeting when a snapshot is re-encoded.
    #[cfg(feature = "json")]
    pub(crate) rejected: BTreeMap<FlagKey, serde_json::Value>,
    pub(crate) flags: BTreeMap<FlagKey, FlagEntry>,
}
impl Ruleset {
    /// Compile a snapshot from validated flags.
    pub fn new(
        environment: EnvironmentKey,
        version: RulesetVersion,
        flags: impl IntoIterator<Item = FlagConfig>,
    ) -> Self {
        Self {
            environment,
            version,
            #[cfg(feature = "json")]
            rejected: BTreeMap::new(),
            flags: flags
                .into_iter()
                .map(|f| (f.key.clone(), FlagEntry::Usable(f)))
                .collect(),
        }
    }
    /// Snapshot revision.
    pub fn version(&self) -> RulesetVersion {
        self.version
    }
    /// Owning environment.
    pub fn environment(&self) -> &EnvironmentKey {
        &self.environment
    }
    /// Iterate in canonical key order.
    pub fn flag_keys(&self) -> impl Iterator<Item = &FlagKey> {
        self.flags.keys()
    }
    /// Declared type if usable.
    pub fn kind(&self, key: &FlagKey) -> Option<FlagKind> {
        match self.flags.get(key) {
            Some(FlagEntry::Usable(f)) => Some(f.kind),
            _ => None,
        }
    }
    /// Look up and evaluate without I/O.
    pub fn evaluate(&self, key: &FlagKey, ctx: &Context) -> Evaluation {
        match self.flags.get(key) {
            Some(FlagEntry::Usable(f)) => f.evaluate(ctx),
            Some(FlagEntry::Unusable(e)) => Evaluation::error(*e),
            None => Evaluation::error(ErrorKind::FlagNotFound),
        }
    }
}
