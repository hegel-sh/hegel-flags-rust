//! Encode canonical snapshots with sorted flag keys.
use crate::*;
use serde_json::{json, Value as Json};
impl From<Value> for Json {
    fn from(v: Value) -> Self {
        match v {
            Value::Null => Self::Null,
            Value::Bool(b) => Self::Bool(b),
            Value::String(s) => Self::String(s),
            Value::Number(n) => Self::from(n),
            Value::Array(a) => Self::Array(a.into_iter().map(Self::from).collect()),
            Value::Object(o) => Self::Object(o.into_iter().map(|(k, v)| (k, v.into())).collect()),
        }
    }
}
fn values(v: &[Value]) -> Vec<Json> {
    v.iter().cloned().map(Json::from).collect()
}
fn target(s: &Serve) -> Json {
    match s {
        Serve::Variation(i) => json!({"variation":i.0}),
        Serve::Rollout(Rollout { bucket_by, weights }) => {
            let shares = weights
                .iter()
                .map(|(i, w)| json!({"variation": i.0, "weight": w.0}))
                .collect::<Vec<_>>();
            json!({"rollout": {"bucketBy": bucket_by.as_str(), "weights": shares}})
        }
    }
}
fn clause(
    Clause {
        attribute,
        op,
        values: v,
    }: &Clause,
) -> Json {
    json!({"attribute":attribute.as_str(),"op":op.as_str(),"values":values(v)})
}
fn rule(Rule { id, clauses, serve }: &Rule) -> Json {
    json!({"id":id.as_str(),"clauses":clauses.iter().map(clause).collect::<Vec<_>>(),"serve":target(serve)})
}
fn encode(
    FlagConfig {
        key: _,
        kind,
        variations,
        salt,
        version,
        state,
        off_variation,
        rules,
        default,
    }: &FlagConfig,
) -> Json {
    json!({
        "kind": kind,
        "version": version,
        "salt": salt.as_str(),
        "variations": values(variations.values()),
        "on": *state == FlagState::On,
        "offVariation": off_variation.0,
        "rules": rules.iter().map(rule).collect::<Vec<_>>(),
        "default": target(default)
    })
}
impl Ruleset {
    /// Encode compact v1 JSON. Unknown fields are discarded.
    pub fn to_json(&self) -> Vec<u8> {
        let Self {
            environment,
            version,
            flags,
            rejected,
        } = self;
        let flags = flags
            .iter()
            .map(|(k, v)| {
                (
                    k.as_str(),
                    match v {
                        FlagEntry::Usable(f) => encode(f),
                        FlagEntry::Unusable(_) => rejected.get(k).cloned().unwrap_or_default(),
                    },
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        json!({"format":"hegel.flags/v1","environment":environment.as_str(),"version":version.0,"flags":flags}).to_string().into_bytes()
    }
}
