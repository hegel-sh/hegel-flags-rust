//! A validated flag has unique rule IDs and every serve points to an existing variation.
use crate::*;
use std::collections::BTreeSet;
macro_rules! identifier {
    ($name:ident,$error:ident,$check:expr) => {
        #[doc=concat!("Validated ",stringify!($name),".")]
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name(String);
        impl $name {
            /// Validate the identifier without normalizing it.
            pub fn new(s: &str) -> Result<Self, InvalidFlag> {
                if ($check)(s) {
                    Ok(Self(s.into()))
                } else {
                    Err(InvalidFlag::$error)
                }
            }
            /// Return the original identifier.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}
fn lower(c: char) -> bool {
    c.is_ascii_lowercase()
}
fn alnum(c: char) -> bool {
    lower(c) || c.is_ascii_digit()
}
identifier!(FlagKey, Key, |s: &str| s.len() <= 64
    && s.starts_with(lower)
    && s.split(['.', '_', '-'])
        .all(|part| !part.is_empty() && part.chars().all(alnum)));
identifier!(EnvironmentKey, Environment, |s: &str| s.len() <= 32
    && s.starts_with(lower)
    && s.chars().all(|c| alnum(c) || c == '-'));
identifier!(RuleId, RuleId, |s: &str| (1..=16).contains(&s.len())
    && s.chars().all(alnum));
identifier!(Salt, Salt, |s: &str| s.len() == 16
    && s.chars()
        .all(|c| "0123456789abcdefghjkmnpqrstvwxyz".contains(c)));
/// Zero-based position within a flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VariationIndex(pub usize);
/// Distinct validated values in serving order.
#[derive(Clone, Debug, PartialEq)]
pub struct Variations(pub(crate) Vec<Value>);
impl Variations {
    /// Validate type, cardinality, uniqueness and encoded size.
    pub fn new(kind: FlagKind, values: Vec<Value>) -> Result<Self, InvalidFlag> {
        if !(2..=20).contains(&values.len())
            || kind == FlagKind::Boolean && values != [true.into(), false.into()]
        {
            return Err(InvalidFlag::Variations);
        }
        for (i, v) in values.iter().enumerate() {
            if !kind.accepts(v) || values.iter().take(i).any(|x| x == v) {
                return Err(InvalidFlag::Variations);
            }
            if kind == FlagKind::Json && v.encoded_len()? > 8192 {
                return Err(InvalidFlag::Size);
            }
        }
        Ok(Self(values))
    }
    /// Values in serving order.
    pub fn values(&self) -> &[Value] {
        &self.0
    }
}
/// Whether targeting applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagState {
    /// Evaluate rules.
    On,
    /// Serve only the off variation.
    Off,
}
/// One environment's complete targeting for a flag.
#[derive(Clone, Debug, PartialEq)]
pub struct FlagConfig {
    pub(crate) key: FlagKey,
    pub(crate) kind: FlagKind,
    pub(crate) variations: Variations,
    pub(crate) salt: Salt,
    pub(crate) version: u64,
    pub(crate) state: FlagState,
    pub(crate) off_variation: VariationIndex,
    pub(crate) rules: Vec<Rule>,
    pub(crate) default: Serve,
}
impl FlagConfig {
    /// Check the entire targeting graph before it can be evaluated.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key: FlagKey,
        kind: FlagKind,
        variations: Variations,
        salt: Salt,
        version: u64,
        state: FlagState,
        off_variation: VariationIndex,
        rules: Vec<Rule>,
        default: Serve,
    ) -> Result<Self, InvalidFlag> {
        let variations = Variations::new(kind, variations.0)?;
        let mut ids = BTreeSet::new();
        if rules.len() > 50 || rules.iter().any(|r| !ids.insert(&r.id)) {
            return Err(InvalidFlag::Rules);
        }
        let n = variations.0.len();
        if off_variation.0 >= n
            || !default.valid_for(n)
            || rules.iter().any(|r| !r.serve.valid_for(n))
        {
            return Err(InvalidFlag::Index);
        }
        Ok(Self {
            key,
            kind,
            variations,
            salt,
            version,
            state,
            off_variation,
            rules,
            default,
        })
    }
    /// Immutable flag identifier.
    pub fn key(&self) -> &FlagKey {
        &self.key
    }
    /// Declared flag type.
    pub fn kind(&self) -> FlagKind {
        self.kind
    }
    /// Revision of this flag.
    pub fn version(&self) -> u64 {
        self.version
    }
}
