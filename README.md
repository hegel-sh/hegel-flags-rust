# Hegel Feature Flags for Rust

The Rust client in [hegel-flags](rust/hegel-flags) polls the delivery endpoint.
The [evaluator](rust/hegel-flags-eval) runs locally without transport or credentials.
Both crates are unpublished. Use a path dependency for local development.

## Try it locally

Run a checkout targeting example with no server or credentials.

    cargo run --locked -p hegel-flags --example testing

This example enables checkout for customers on the pro plan.

```rust
use hegel_flags::{Client, Context, TestData};

fn main() -> Result<(), hegel_flags::InvalidContext> {
    let data = TestData::new();
    data.flag("checkout").serve_when("plan", ["pro"], true).otherwise(false);
    let client = Client::from_test_data(&data);
    let ctx = Context::new("acme")?.with("plan", "pro");

    assert!(client.bool_variation("checkout", &ctx, false));
    Ok(())
}
```

See the [HTTP example](rust/hegel-flags/examples/basic.rs) for server
initialization. Keep SDK keys on the server. Evaluation reads a local
snapshot and keeps context attributes in the process.

## Conformance

For another language, implement the [v1 ruleset](spec/ruleset-v1.md) and
check the [schema](spec/ruleset-v1.schema.json). Run every case in
[the vectors](spec/vectors), including per-flag failures and independent
bucket values. Match the value, variation, rule identity and placement.
The Rust reference runner is in rust/hegel-flags-eval/tests/vectors.rs.

## Delivery compatibility

The SDK expects GET /sdk/v1/ruleset and a quoted strong ETag.
The token consists of hegel_sdk_, a 26-character TypeID suffix, 52 lowercase
Crockford base32 secret characters and six checksum digits. Six digits hold
30 bits. This implementation takes the low 30 bits of IEEE CRC-32 of all
preceding ASCII bytes, encoded most significant digit first. The future
delivery service must use the same convention. The checksum detects typos.
It does not authenticate a request.

Both crates use MIT OR Apache-2.0. Publication is disabled. When preparing a
registry release, publish the evaluator first so Cargo can resolve the client.

To check both source packages before the evaluator is published, run from
the repository root with the local workspace dependency override.

    cargo package --allow-dirty --no-verify -p hegel-flags-eval
    cargo package --allow-dirty --no-verify -p hegel-flags --config "patch.crates-io.hegel-flags-eval.path='$PWD/rust/hegel-flags-eval'"
