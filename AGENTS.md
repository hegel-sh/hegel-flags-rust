# Hegel Rust SDK contributor guide

## Project structure

This Cargo workspace contains two server-side feature flag crates.

- `rust/hegel-flags-eval` owns the validated model, targeting rules, deterministic bucketing and optional JSON codec. It must build with zero dependencies when default features are disabled.
- `rust/hegel-flags` owns the public client, typed fallbacks, local snapshots, test data and optional HTTP polling. It depends on the evaluator. Keep both crates independent of Hegel application code.
- `spec/` contains the wire format, JSON Schema and cross-language conformance vectors. Runnable examples live in `rust/hegel-flags/examples/`.

## Coding style and naming conventions

Follow `rustfmt` defaults with four-space indentation, `snake_case` functions and modules, and `CamelCase` types. Name modules after their responsibility. Group each type with its implementation and close helpers. Keep module roots focused on declarations, documentation and re-exports.

Use the same domain terms in code, documentation and examples. Validate inputs at construction. Keep wire conversions in the codec and targeting decisions in the evaluator. Document public APIs, failure behavior and defaults with rustdoc. Explain why a constraint exists when it is easy to miss.

Keep evaluation synchronous, deterministic and free of I/O. Never hold a snapshot lock across a network request. A failed refresh must preserve the last good snapshot. Return the caller's fallback with a reason when evaluation cannot produce a usable value. Avoid unchecked indexing, panics, `unwrap()` and `expect()` in library code.

## Security and compatibility

Keep server credentials out of browsers, source control, logs, errors and debug output. Use synthetic keys and local servers in tests. Evaluation contexts stay in the caller's process.

Preserve the minimum Rust version declared in both manifests. Keep HTTP and JSON dependencies behind their feature flags. Review dependency and lockfile changes together. Treat changes to existing vector results or bucketing as breaking changes. Document compatibility impacts and update the relevant changelog, schema, vectors and examples together.

## Testing guidelines

Colocate unit tests with the behavior they cover. Put public API and contract tests in each crate's `tests/` directory. Name tests for observable behavior, such as `a_missing_attribute_never_matches_not_in`. Add a regression test for each bug. Use independent expected values for new conformance cases.

Run these checks from the repository root.

```sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo test --workspace --locked --no-default-features
cargo test --locked -p hegel-flags --no-default-features --features json
cargo clippy --workspace --locked --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --locked --no-deps
cargo run --locked -p hegel-flags --example testing
```

## Commit and pull request guidelines

Use short imperative subjects with optional Conventional Commit prefixes such as `feat:`, `fix:` and `docs:`. Keep each commit focused on one change. Do not add `Co-Authored-By:` trailers.

Pull requests should describe the user-visible behavior, explain the implementation, link relevant issues and list checks run. Include a usage example for public API changes and migration guidance for breaking changes. Call out changes to feature defaults, dependencies, wire compatibility or the minimum Rust version.

Keep publication disabled until a release is explicitly authorized. Both crates are dual-licensed under MIT OR Apache-2.0.
