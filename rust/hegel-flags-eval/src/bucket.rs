//! Stable assignments use MurmurHash3 x86-32 with seed zero.
use crate::*;
fn murmur3_x86_32(bytes: &[u8], mut h: u32) -> u32 {
    let mix = |x: u32| {
        x.wrapping_mul(0xcc9e2d51)
            .rotate_left(15)
            .wrapping_mul(0x1b873593)
    };
    let mut words = bytes.chunks_exact(4);
    for word in &mut words {
        if let Ok(bytes) = word.try_into() {
            h = (h ^ mix(u32::from_le_bytes(bytes)))
                .rotate_left(13)
                .wrapping_mul(5)
                .wrapping_add(0xe6546b64);
        }
    }
    let tail = words
        .remainder()
        .iter()
        .rev()
        .fold(0, |n, b| (n << 8) | u32::from(*b));
    h ^= mix(tail) ^ bytes.len() as u32;
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    h ^ (h >> 16)
}
/// Canonical input, absent for unsupported attributes.
pub struct BucketValue(Option<String>);
impl BucketValue {
    /// Normalize integers to decimal including negative zero.
    pub fn from_attribute(value: Option<&Value>) -> Self {
        Self(match value {
            Some(Value::String(s)) => Some(s.clone()),
            Some(Value::Number(n)) if n.fract() == 0.0 => Some(if *n == 0.0 {
                "0".into()
            } else {
                format!("{n:.0}")
            }),
            _ => None,
        })
    }
}
/// Position in the half-open range 0..100000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bucket(u32);
impl Bucket {
    /// Assign one subject deterministically.
    pub fn of(flag: &FlagKey, salt: &Salt, value: BucketValue) -> Self {
        Self(value.0.map_or(0, |v| {
            murmur3_x86_32(format!("{flag}.{salt}.{v}").as_bytes(), 0) % 100000
        }))
    }
    /// Zero-based bucket number.
    pub fn get(self) -> u32 {
        self.0
    }
}
#[test]
fn published_murmur_vectors_match() {
    for (input, seed, expected) in [
        ("", 0, 0),
        ("", 1, 0x514e28b7),
        ("hello", 0, 0x248bfa47),
        ("The quick brown fox jumps over the lazy dog", 0, 0x2e4ff723),
    ] {
        assert_eq!(murmur3_x86_32(input.as_bytes(), seed), expected)
    }
}
