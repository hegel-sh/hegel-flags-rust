# hegel-flags-eval

Deterministic local evaluation for server-side feature flags. Disable default
features for a dependency-free model. The default json feature adds the v1 codec.

```rust
use hegel_flags_eval::{Context, FlagKey, Ruleset};
let snapshot = Ruleset::from_json(&std::fs::read("flags.json")?)?;
let ctx = Context::new("org-123")?.with("plan", "pro");
let decision = snapshot.evaluate(&FlagKey::new("checkout")?, &ctx);
println!("{:?}", decision.reason);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Rules select the first match. An invalid flag cannot disable unrelated flags.
Semantic versioning applies. Any change to existing conformance vector results
requires a major release. Licensed under MIT OR Apache-2.0.
