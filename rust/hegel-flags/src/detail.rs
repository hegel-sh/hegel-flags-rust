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
