//! Decode each flag separately so invalid entries never poison the snapshot.
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
#[derive(Deserialize)]
pub(super) struct Document {
    pub format: String,
    pub environment: String,
    pub version: u64,
    #[serde(default)]
    pub flags: BTreeMap<String, Value>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Flag {
    pub kind: crate::FlagKind,
    pub version: u64,
    pub salt: String,
    pub variations: Vec<Value>,
    pub on: bool,
    pub off_variation: usize,
    pub rules: Vec<Rule>,
    pub default: Value,
}
#[derive(Deserialize)]
pub(super) struct Rule {
    pub id: String,
    pub clauses: Vec<Clause>,
    pub serve: Value,
}
#[derive(Deserialize)]
pub(super) struct Clause {
    pub attribute: String,
    pub op: String,
    pub values: Vec<Value>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Rollout {
    pub bucket_by: Option<String>,
    pub weights: Vec<Share>,
}
#[derive(Deserialize)]
pub(super) struct Share {
    pub variation: usize,
    pub weight: u32,
}
