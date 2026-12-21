//! Typed decisions preserve the reason for every fallback.
use crate::*;
use hegel_flags_eval::Evaluation;
/// A typed value and its decision path.
#[derive(Clone, Debug, PartialEq)]
pub struct EvaluationDetail<T> {
    /// Variation value or caller's fallback.
    pub value: T,
    /// Index when evaluation succeeded.
    pub variation: Option<VariationIndex>,
    /// Why this value was chosen.
    pub reason: Reason,
}
impl<T> EvaluationDetail<T> {
    pub(crate) fn typed(
        result: Evaluation,
        fallback: T,
        convert: impl FnOnce(Value) -> Option<T>,
    ) -> Self {
        let Evaluation {
            value,
            variation,
            reason,
        } = result;
        if variation.is_some() {
            if let Some(value) = convert(value) {
                return Self {
                    value,
                    variation,
                    reason,
                };
            }
        }
        Self {
            value: fallback,
            variation: None,
            reason: if variation.is_some() {
                Reason::Error(ErrorKind::WrongType)
            } else {
                reason
            },
        }
    }
}

impl<T> EvaluationDetail<T> {
    /// Returns the evaluation error, or `None` for a selected variation.
    pub fn error_kind(&self) -> Option<ErrorKind> {
        match &self.reason {
            Reason::Error(kind) => Some(*kind),
            _ => None,
        }
    }

    /// Returns whether the caller's fallback was used.
    pub fn is_fallback(&self) -> bool {
        self.variation.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_indicator_distinguishes_selected_variations() {
        let fallback = EvaluationDetail {
            value: false,
            variation: None,
            reason: Reason::Error(ErrorKind::NotReady),
        };
        let selected = EvaluationDetail {
            value: false,
            variation: Some(VariationIndex(0)),
            reason: Reason::Off,
        };
        assert_eq!(fallback.error_kind(), Some(ErrorKind::NotReady));
        assert_eq!(selected.error_kind(), None);
        assert!(fallback.is_fallback());
        assert!(!selected.is_fallback());
    }
}
