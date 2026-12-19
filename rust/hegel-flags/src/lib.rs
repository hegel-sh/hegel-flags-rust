//! Server-side flags with synchronous local evaluation. Never put an SDK key in a browser.
//! HTTP clients poll in the background and serve defaults until ready. On Lambda,
//! enable refresh_when_stale to wake the poller after thaw. Offline clients always
//! return defaults. Test data can be changed during a test.
//! ```
//! use hegel_flags::{Client, Context, TestData};
//! let data = TestData::new();
//! data.flag("checkout").serve_when("plan", ["pro"], true).otherwise(false);
//! let client = Client::from_test_data(&data);
//! let ctx = Context::new("org-1")?.with("plan", "pro");
//! assert!(client.bool_variation("checkout", &ctx, false));
//! # Ok::<(), hegel_flags::InvalidContext>(())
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
pub use hegel_flags_eval::{
    Context, ErrorKind, InvalidContext, Placement, Reason, RulesetVersion, Value, VariationIndex,
};
mod client;
mod detail;
mod sdk_key;
mod store;
mod test_data;
pub use client::*;
pub use detail::*;
pub use sdk_key::*;
pub use store::Readiness;
pub use test_data::*;
#[cfg(feature = "http")]
mod http;
#[cfg(feature = "http")]
pub use http::{BuildError, ClientBuilder};
