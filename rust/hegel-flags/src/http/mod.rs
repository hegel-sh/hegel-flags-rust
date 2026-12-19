//! Background delivery over authenticated HTTP.
mod backoff;
mod poller;
pub(crate) use poller::Poller;
pub use poller::{BuildError, ClientBuilder};
