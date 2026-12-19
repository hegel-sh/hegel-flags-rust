//! Rollouts cover exactly 100000 buckets in declaration order.
use crate::*;
use std::collections::BTreeSet;
/// Thousandths of a percent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weight(pub(crate) u32);
impl Weight {
    /// Validate a share of the rollout.
    pub fn new(n: u32) -> Result<Self, InvalidFlag> {
        (n <= 100000).then_some(Self(n)).ok_or(InvalidFlag::Weight)
    }
}
/// Stable traffic allocation.
#[derive(Clone, Debug, PartialEq)]
pub struct Rollout {
    pub(crate) bucket_by: AttributeName,
    pub(crate) weights: Vec<(VariationIndex, Weight)>,
}
impl Rollout {
    /// Use the subject key unless another attribute is specified.
    pub fn new(
        bucket_by: Option<AttributeName>,
        weights: Vec<(VariationIndex, Weight)>,
    ) -> Result<Self, InvalidFlag> {
        let mut seen = BTreeSet::new();
        if weights.len() > 20
            || weights.iter().any(|(i, _)| !seen.insert(i))
            || weights.iter().map(|(_, w)| w.0).sum::<u32>() != 100000
        {
            return Err(InvalidFlag::Rollout);
        }
        Ok(Self {
            bucket_by: bucket_by.unwrap_or_else(AttributeName::key),
            weights,
        })
    }
}
/// Result selected by a rule or default.
#[derive(Clone, Debug, PartialEq)]
pub enum Serve {
    /// Fixed variation.
    Variation(VariationIndex),
    /// Deterministic weighted selection.
    Rollout(Rollout),
}
impl Serve {
    pub(crate) fn valid_for(&self, n: usize) -> bool {
        match self {
            Self::Variation(i) => i.0 < n,
            Self::Rollout(r) => r.weights.iter().all(|(i, _)| i.0 < n),
        }
    }
}
impl Rollout {
    /// Compute the subject's position independently of current weights.
    pub fn bucket(&self, ctx: &Context, key: &FlagKey, salt: &Salt) -> Bucket {
        Bucket::of(
            key,
            salt,
            BucketValue::from_attribute(ctx.attribute(&self.bucket_by)),
        )
    }
    /// Select the first cumulative weight strictly above the bucket.
    pub fn variation_for(&self, bucket: Bucket) -> VariationIndex {
        let mut end = 0;
        for (i, w) in &self.weights {
            end += w.0;
            if bucket.get() < end {
                return *i;
            }
        }
        VariationIndex(0)
    }
}
impl Serve {
    /// Resolve the variation and explain its placement.
    pub fn resolve(
        &self,
        ctx: &Context,
        key: &FlagKey,
        salt: &Salt,
    ) -> (VariationIndex, Placement) {
        match self {
            Self::Variation(i) => (*i, Placement::Fixed),
            Self::Rollout(r) => {
                let bucket = r.bucket(ctx, key, salt);
                (r.variation_for(bucket), Placement::InRollout { bucket })
            }
        }
    }
}
