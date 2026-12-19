//! Mutable fixtures compile into ordinary production flag configurations.
use crate::{store::RulesetStore, *};
use hegel_flags_eval::*;
use std::{collections::BTreeMap, sync::Mutex};
#[derive(Default)]
struct Fixtures {
    revision: u64,
    flags: BTreeMap<String, Fixture>,
}
#[derive(Clone, Default)]
struct Fixture {
    state: Option<FlagState>,
    fallback: Option<Value>,
    conditions: Vec<(String, Vec<Value>, Value)>,
}
/// In-process source shared with all clients constructed from it.
pub struct TestData {
    pub(crate) store: RulesetStore,
    fixtures: Mutex<Fixtures>,
}
impl Default for TestData {
    fn default() -> Self {
        let store = RulesetStore::default();
        if let Ok(env) = EnvironmentKey::new("test") {
            store.replace(Ruleset::new(env, RulesetVersion(0), []));
        }
        Self {
            store,
            fixtures: Mutex::default(),
        }
    }
}
impl TestData {
    /// Start with an empty, ready snapshot.
    pub fn new() -> Self {
        Self::default()
    }
    /// Edit one flag. Completed edits are immediately visible.
    pub fn flag<'a>(&'a self, key: &str) -> FlagBuilder<'a> {
        FlagBuilder {
            data: self,
            key: key.into(),
            pending: Fixture::default(),
        }
    }
}
/// Fluent test flag definition.
pub struct FlagBuilder<'a> {
    data: &'a TestData,
    key: String,
    pending: Fixture,
}
impl FlagBuilder<'_> {
    /// Enable targeting.
    pub fn on(mut self) -> Self {
        self.pending.state = Some(FlagState::On);
        self.apply();
        self
    }
    /// Serve the off variation.
    pub fn off(mut self) {
        self.pending.state = Some(FlagState::Off);
        self.apply()
    }
    /// Replace targeting with a constant.
    pub fn serve(mut self, value: impl Into<Value>) {
        self.pending.conditions.clear();
        self.otherwise(value)
    }
    /// Append a membership rule, completed with otherwise.
    pub fn serve_when(
        mut self,
        name: &str,
        values: impl IntoIterator<Item = impl Into<Value>>,
        value: impl Into<Value>,
    ) -> Self {
        self.pending.conditions.push((
            name.into(),
            values.into_iter().map(Into::into).collect(),
            value.into(),
        ));
        self
    }
    /// Set the value for subjects outside all rules.
    pub fn otherwise(mut self, value: impl Into<Value>) {
        self.pending.fallback = Some(value.into());
        self.apply()
    }
    fn apply(&self) {
        let mut all = self.data.fixtures.lock().unwrap_or_else(|e| e.into_inner());
        let mut next = self.pending.clone();
        if next.fallback.is_none() {
            if let Some(old) = all.flags.get(&self.key) {
                next.conditions = old.conditions.clone();
                next.fallback = old.fallback.clone()
            }
        }
        all.revision += 1;
        all.flags.insert(self.key.clone(), next);
        if let Ok(env) = EnvironmentKey::new("test") {
            let flags = all
                .flags
                .iter()
                .filter_map(|(key, f)| f.compile(key, all.revision).ok());
            self.data
                .store
                .replace(Ruleset::new(env, RulesetVersion(all.revision), flags));
        }
    }
}
impl Fixture {
    fn compile(&self, key: &str, version: u64) -> Result<FlagConfig, InvalidFlag> {
        let fallback = self.fallback.clone().unwrap_or(Value::Bool(true));
        let (kind, mut values) = match &fallback {
            Value::Bool(_) => (FlagKind::Boolean, vec![true.into(), false.into()]),
            Value::String(_) => (FlagKind::String, vec!["".into()]),
            Value::Number(_) => (FlagKind::Number, vec![0.into()]),
            _ => (FlagKind::Json, vec![Value::Null]),
        };
        let off = VariationIndex(usize::from(kind == FlagKind::Boolean));
        let mut add = |value: Value| {
            let idx = values.iter().position(|v| *v == value).unwrap_or_else(|| {
                values.push(value);
                values.len() - 1
            });
            Serve::Variation(VariationIndex(idx))
        };
        let default = add(fallback);
        let mut rules = vec![];
        for (i, (name, tests, result)) in self.conditions.iter().enumerate() {
            let attribute = AttributeName::new(name).map_err(|_| InvalidFlag::Clause)?;
            let clause = Clause::new(attribute, Operator::In, tests.clone())?;
            rules.push(Rule::new(
                RuleId::new(&format!("r{i}"))?,
                vec![clause],
                add(result.clone()),
            )?)
        }
        if values.len() == 1 {
            values.push(match kind {
                FlagKind::Number => 1.into(),
                FlagKind::String => "test".into(),
                _ => true.into(),
            })
        }
        FlagConfig::new(
            FlagKey::new(key)?,
            kind,
            Variations::new(kind, values)?,
            Salt::new("0000000000000000")?,
            version,
            self.state.unwrap_or(FlagState::On),
            off,
            rules,
            default,
        )
    }
}
