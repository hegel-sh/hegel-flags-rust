//! Deterministic, local evaluation of Hegel feature flags.
//! Disable default features to build without a JSON parser.
//! ```
//! use hegel_flags_eval::Context;
//! let customer = Context::new("acme")?.with("plan", "pro");
//! # Ok::<(), hegel_flags_eval::InvalidContext>(())
//! ```
#![deny(missing_docs, unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic
    )
)]
mod error;
pub use error::*;
mod value;
pub use value::*;
mod context;
pub use context::*;
mod flag;
pub use flag::*;
mod rule;
pub use rule::*;
mod serve;
pub use serve::*;
mod bucket;
pub use bucket::*;
mod evaluation;
pub use evaluation::*;
mod ruleset;
pub use ruleset::*;
#[cfg(feature = "json")]
pub mod json;
