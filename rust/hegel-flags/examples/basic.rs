//! Set HEGEL_SDK_KEY and HEGEL_API_URL in the server environment.
use hegel_flags::{Client, Context};
use std::{env, time::Duration};
#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder(env::var("HEGEL_SDK_KEY")?)
        .base_url(env::var("HEGEL_API_URL")?)
        .build()?;
    let status = client.wait_until_ready(Duration::from_secs(2)).await;
    let ctx = Context::new("org-123")?.with("plan", "pro");
    println!(
        "{status:?} {:?}",
        client.bool_variation_detail("checkout", &ctx, false)
    );
    client.close().await;
    Ok(())
}
