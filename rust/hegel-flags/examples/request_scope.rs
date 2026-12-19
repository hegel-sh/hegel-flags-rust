//! Pass the shared client and trusted identity from a request handler.
use hegel_flags::{Client, Context, InvalidContext};
fn checkout(client: &Client, org: &str, plan: &str) -> Result<bool, InvalidContext> {
    let ctx = Context::new(org)?.with("plan", plan);
    Ok(client.bool_variation("checkout", &ctx, false))
}
fn main() -> Result<(), InvalidContext> {
    println!(
        "New checkout enabled? {}",
        checkout(&Client::offline(), "org-123", "free")?
    );
    Ok(())
}
