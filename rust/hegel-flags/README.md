# hegel-flags

Server-side Rust client. Never ship server SDK keys to browsers. Create one
client in a Tokio runtime, then clone it for request handlers. Context data
stays in the process. See examples/basic.rs for startup and shutdown.

```toml
[dependencies]
hegel-flags = { path = "rust/hegel-flags" }
```

```rust
use hegel_flags::{Client, Context, TestData};

let data = TestData::new();
data.flag("checkout").serve_when("plan", ["pro"], true).otherwise(false);
let flags = Client::from_test_data(&data);
let ctx = Context::new("org-1")?.with("plan", "pro");
assert!(flags.bool_variation("checkout", &ctx, false));
```

The HTTP client requires an explicit HTTPS base URL and environment key.
Polling starts immediately, defaults to 30 seconds and has a 10 second
minimum. Use wait_until_ready to bound startup latency. Before the first
snapshot, offline, on missing keys or type mismatches, callers get their
fallback. Use the corresponding _detail method to inspect why. A transient
failure keeps the last good snapshot. A 401 also stops polling. Rebuild with
a replacement credential to resume. Call refresh_when_stale on the builder
for Lambda. Server-side authorization must remain independent of flags.

Disable default features for offline and TestData clients. Enable just json
for Client::from_ruleset_file without a runtime. The http feature includes json.
Semantic versioning applies. Changes to existing evaluation vector results
require a major release. Licensed under MIT OR Apache-2.0.
