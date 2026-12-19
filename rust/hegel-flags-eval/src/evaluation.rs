//! A decision includes its provenance even when no variation is available.
use crate::*;
/// Why a fallback is necessary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// No flag with that key.
    FlagNotFound,
    /// Accessor disagrees with the flag type.
    WrongType,
    /// No snapshot loaded.
    NotReady,
    /// Invalid configuration.
    MalformedFlag,
    /// Unknown targeting feature.
    Unsupported,
}
/// How a matching serve selected a variation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Direct assignment.
    Fixed,
    /// Weighted assignment.
    InRollout {
        /// Stable subject position.
        bucket: Bucket,
    },
}
/// Decision path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Disabled flag.
    Off,
    /// First matching rule.
    RuleMatch {
        /// Zero-based rule position.
        index: usize,
        /// Stable rule identifier.
        id: RuleId,
        /// Assignment method.
        placement: Placement,
    },
    /// No rule matched.
    Default {
        /// Assignment method.
        placement: Placement,
    },
    /// No usable variation.
    Error(ErrorKind),
}
/// Untyped evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation {
    /// Selected value or null for an error.
    pub value: Value,
    /// Selected position, absent on errors.
    pub variation: Option<VariationIndex>,
    /// Decision path.
    pub reason: Reason,
}
impl Evaluation {
    /// Represent a failed decision without a variation.
    pub fn error(error: ErrorKind) -> Self {
        Self {
            value: Value::Null,
            variation: None,
            reason: Reason::Error(error),
        }
    }
}
impl FlagConfig {
    /// Evaluate in order, bypassing all rules when disabled.
    pub fn evaluate(&self, ctx: &Context) -> Evaluation {
        let selected = |i: VariationIndex, reason| Evaluation {
            value: self.variations.0.get(i.0).cloned().unwrap_or(Value::Null),
            variation: Some(i),
            reason,
        };
        if self.state == FlagState::Off {
            return selected(self.off_variation, Reason::Off);
        }
        for (index, r) in self.rules.iter().enumerate() {
            if r.matches(ctx) {
                let (i, placement) = r.serve.resolve(ctx, &self.key, &self.salt);
                return selected(
                    i,
                    Reason::RuleMatch {
                        index,
                        id: r.id.clone(),
                        placement,
                    },
                );
            }
        }
        let (i, placement) = self.default.resolve(ctx, &self.key, &self.salt);
        selected(i, Reason::Default { placement })
    }
}
