//! Contexts are local. The subject key cannot be overridden by attributes.
use crate::{InvalidContext, Value};
use std::collections::BTreeMap;
/// Stable subject identifier.
#[derive(Clone, Debug)]
pub struct ContextKey(String);
impl ContextKey {
    /// Accept nonblank keys with up to 256 Unicode scalars.
    pub fn new(key: impl Into<String>) -> Result<Self, InvalidContext> {
        let s = key.into();
        if s.trim().is_empty() || s.chars().count() > 256 {
            return Err(InvalidContext::Key);
        }
        Ok(Self(s))
    }
    /// Subject identifier as supplied.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
/// A case-sensitive attribute name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AttributeName(String);
impl AttributeName {
    /// Validate a name for use in a clause or rollout.
    pub fn new(s: &str) -> Result<Self, InvalidContext> {
        if s.len() > 64
            || !s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            || !s
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
        {
            return Err(InvalidContext::Attribute);
        }
        Ok(Self(s.into()))
    }
    /// The reserved subject key.
    pub fn key() -> Self {
        Self("key".into())
    }
    /// Original spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
/// Local evaluation inputs.
#[derive(Clone, Debug)]
pub struct Context {
    key: ContextKey,
    attributes: BTreeMap<AttributeName, Value>,
}
impl Context {
    /// Start with the reserved key only.
    pub fn new(key: impl Into<String>) -> Result<Self, InvalidContext> {
        let key = ContextKey::new(key)?;
        let attributes = BTreeMap::from([(AttributeName::key(), Value::from(key.as_str()))]);
        Ok(Self { key, attributes })
    }
    /// The stable subject identifier.
    pub fn key(&self) -> &ContextKey {
        &self.key
    }
    /// Add or replace a valid attribute. Reserved and invalid names are ignored.
    pub fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        if let Ok(name) = AttributeName::new(name) {
            let v = value.into();
            if name.as_str() != "key" && v.encoded_len().is_ok() {
                self.attributes.insert(name, v);
            }
        }
        self
    }
    /// Add an attribute and report invalid names, reserved keys or oversized values.
    pub fn try_with(mut self, name: &str, value: impl Into<Value>) -> Result<Self, InvalidContext> {
        let name = AttributeName::new(name)?;
        let value = value.into();
        if name.as_str() == "key" || value.encoded_len().is_err() {
            return Err(InvalidContext::Attribute);
        }
        self.attributes.insert(name, value);
        Ok(self)
    }
    /// Look up an attribute without coercion.
    pub fn attribute(&self, name: &AttributeName) -> Option<&Value> {
        self.attributes.get(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validated_attributes_reject_reserved_and_invalid_names() {
        assert!(Context::new("user")
            .unwrap()
            .try_with("key", "other")
            .is_err());
        assert!(Context::new("user")
            .unwrap()
            .try_with("bad name", "value")
            .is_err());
        let context = Context::new("user")
            .unwrap()
            .try_with("plan", "pro")
            .unwrap();
        assert_eq!(
            context.attribute(&AttributeName::new("plan").unwrap()),
            Some(&Value::from("pro"))
        );
    }
}
