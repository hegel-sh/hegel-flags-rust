//! Only envelope errors prevent loading the other flags.
use super::wire;
use crate::*;
use serde_json::Value as Json;
/// Unreadable snapshot.
#[derive(Debug, PartialEq, Eq)]
pub enum RulesetError {
    /// Missing or malformed envelope.
    Document,
    /// Incompatible format version.
    Format,
}
impl std::fmt::Display for RulesetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Document => "Invalid ruleset document",
            Self::Format => "Unsupported ruleset format",
        })
    }
}
impl std::error::Error for RulesetError {}
impl From<Json> for Value {
    fn from(v: Json) -> Self {
        match v {
            Json::Null => Self::Null,
            Json::Bool(b) => Self::Bool(b),
            Json::String(s) => Self::String(s),
            Json::Number(n) => n.as_f64().map_or(Self::Null, Self::Number),
            Json::Array(a) => Self::Array(a.into_iter().map(Self::from).collect()),
            Json::Object(o) => Self::Object(o.into_iter().map(|(k, v)| (k, v.into())).collect()),
        }
    }
}
fn attribute(name: &str) -> Result<AttributeName, InvalidFlag> {
    AttributeName::new(name).map_err(|_| InvalidFlag::Clause)
}
fn serve(v: Json) -> Result<Serve, InvalidFlag> {
    let Json::Object(mut obj) = v else {
        return Err(InvalidFlag::Index);
    };
    match (obj.remove("variation"), obj.remove("rollout")) {
        (Some(index), None) => Ok(Serve::Variation(VariationIndex(
            serde_json::from_value(index).map_err(|_| InvalidFlag::Index)?,
        ))),
        (None, Some(raw)) => {
            let wire::Rollout { bucket_by, weights } =
                serde_json::from_value(raw).map_err(|_| InvalidFlag::Rollout)?;
            let shares = weights
                .into_iter()
                .map(|wire::Share { variation, weight }| {
                    Ok((VariationIndex(variation), Weight::new(weight)?))
                })
                .collect::<Result<_, InvalidFlag>>()?;
            Ok(Serve::Rollout(Rollout::new(
                bucket_by.as_deref().map(attribute).transpose()?,
                shares,
            )?))
        }
        (None, None) if !obj.is_empty() => Err(InvalidFlag::Unsupported),
        _ => Err(InvalidFlag::Index),
    }
}
fn rule(
    wire::Rule {
        id,
        clauses,
        serve: target,
    }: wire::Rule,
) -> Result<Rule, InvalidFlag> {
    let clauses = clauses
        .into_iter()
        .map(
            |wire::Clause {
                 attribute: name,
                 op,
                 values,
             }| {
                Clause::new(
                    attribute(&name)?,
                    Operator::parse(&op)?,
                    values.into_iter().map(Value::from).collect(),
                )
            },
        )
        .collect::<Result<_, _>>()?;
    Rule::new(RuleId::new(&id)?, clauses, serve(target)?)
}
fn decode(key: FlagKey, raw: Json) -> Result<FlagConfig, InvalidFlag> {
    let wire::Flag {
        kind,
        version,
        salt,
        variations,
        on,
        off_variation,
        rules,
        default,
    } = serde_json::from_value(raw).map_err(|_| InvalidFlag::Variations)?;
    FlagConfig::new(
        key,
        kind,
        Variations::new(kind, variations.into_iter().map(Value::from).collect())?,
        Salt::new(&salt)?,
        version,
        if on { FlagState::On } else { FlagState::Off },
        VariationIndex(off_variation),
        rules.into_iter().map(rule).collect::<Result<_, _>>()?,
        serve(default)?,
    )
}
impl Ruleset {
    /// Decode a snapshot, retaining independent errors for broken flags.
    pub fn from_json(bytes: &[u8]) -> Result<Self, RulesetError> {
        let wire::Document {
            format,
            environment,
            version,
            flags,
        } = serde_json::from_slice(bytes).map_err(|_| RulesetError::Document)?;
        if format != "hegel.flags/v1" {
            return Err(RulesetError::Format);
        }
        let environment = EnvironmentKey::new(&environment).map_err(|_| RulesetError::Document)?;
        let mut rejected = std::collections::BTreeMap::new();
        let flags = flags
            .into_iter()
            .filter_map(|(name, v)| {
                let key = FlagKey::new(&name).ok()?;
                let entry = match decode(key.clone(), v.clone()) {
                    Ok(f) => FlagEntry::Usable(f),
                    Err(InvalidFlag::Unsupported) => FlagEntry::Unusable(ErrorKind::Unsupported),
                    Err(_) => FlagEntry::Unusable(ErrorKind::MalformedFlag),
                };
                if matches!(entry, FlagEntry::Unusable(_)) {
                    rejected.insert(key.clone(), v);
                }
                Some((key, entry))
            })
            .collect();
        Ok(Self {
            environment,
            version: RulesetVersion(version),
            rejected,
            flags,
        })
    }
}
