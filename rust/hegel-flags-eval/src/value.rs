//! Values follow the JSON data model with finite double precision numbers.
use crate::InvalidFlag;
use std::collections::BTreeMap;
/// Portable context attribute or variation.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Explicit null.
    Null,
    /// Truth value.
    Bool(bool),
    /// Use [Value::number] to check finiteness.
    Number(f64),
    /// Unicode text.
    String(String),
    /// Ordered elements.
    Array(Vec<Value>),
    /// Fields sorted by name.
    Object(BTreeMap<String, Value>),
}
/// JSON type of a single value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueKind {
    /// Null.
    Null,
    /// Boolean.
    Bool,
    /// Double.
    Number,
    /// Text.
    String,
    /// List.
    Array,
    /// Map.
    Object,
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Self::String(v.into())
    }
}
impl From<&String> for Value {
    fn from(v: &String) -> Self {
        Self::String(v.clone())
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Self::String(v)
    }
}
impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}
impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Self::Number(v.into())
    }
}
impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Self::Number(v)
    }
}
impl Value {
    /// Reject infinities and NaN.
    pub fn number(n: f64) -> Result<Self, InvalidFlag> {
        n.is_finite()
            .then_some(Self::Number(n))
            .ok_or(InvalidFlag::Number)
    }
    /// Return the JSON type.
    pub fn kind(&self) -> ValueKind {
        match self {
            Self::Null => ValueKind::Null,
            Self::Bool(_) => ValueKind::Bool,
            Self::Number(_) => ValueKind::Number,
            Self::String(_) => ValueKind::String,
            Self::Object(_) => ValueKind::Object,
            Self::Array(_) => ValueKind::Array,
        }
    }
    pub(crate) fn encoded_len(&self) -> Result<usize, InvalidFlag> {
        fn quoted(s: &str) -> usize {
            2 + s
                .bytes()
                .map(|b| match b {
                    b'"' | b'\\' | 8 | 9 | 10 | 12 | 13 => 2,
                    0..=31 => 6,
                    _ => 1,
                })
                .sum::<usize>()
        }
        Ok(match self {
            Self::Null | Self::Bool(true) => 4,
            Self::Bool(false) => 5,
            Self::Number(n) => {
                Self::number(*n)?;
                format!("{n:?}").len()
            }
            Self::String(s) => quoted(s),
            Self::Array(a) => a.iter().try_fold(2 + a.len().saturating_sub(1), |n, x| {
                x.encoded_len().map(|l| n + l)
            })?,
            Self::Object(o) => o
                .iter()
                .try_fold(2 + o.len().saturating_sub(1), |n, (k, x)| {
                    x.encoded_len().map(|l| n + quoted(k) + 1 + l)
                })?,
        })
    }
}
/// Declared variation type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    feature = "json",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
pub enum FlagKind {
    /// True or false.
    Boolean,
    /// Text.
    String,
    /// Finite double.
    Number,
    /// Any JSON value.
    Json,
}
impl FlagKind {
    /// Check a candidate variation's type.
    pub fn accepts(self, v: &Value) -> bool {
        match self {
            Self::Boolean => matches!(v, Value::Bool(_)),
            Self::String => matches!(v, Value::String(_)),
            Self::Number => matches!(v,Value::Number(n) if n.is_finite()),
            Self::Json => v.encoded_len().is_ok(),
        }
    }
}
