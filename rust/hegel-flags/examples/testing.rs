//! Run without credentials or a server.
use hegel_flags::{Client, Context, InvalidContext, TestData};
fn main() -> Result<(), InvalidContext> {
    let data = TestData::new();
    let client = Client::from_test_data(&data);
    data.flag("checkout")
        .serve_when("plan", ["pro"], true)
        .otherwise(false);
    for plan in ["pro", "free"] {
        let ctx = Context::new(format!("org-{plan}"))?.with("plan", plan);
        let result = client.bool_variation_detail("checkout", &ctx, false);
        println!("{plan} → {} ({:?})", result.value, result.reason);
        assert_eq!(result.value, plan == "pro");
    }
    data.flag("checkout").off();
    let ctx = Context::new("org-pro")?.with("plan", "pro");
    assert!(!client.bool_variation("checkout", &ctx, true));
    Ok(())
}
