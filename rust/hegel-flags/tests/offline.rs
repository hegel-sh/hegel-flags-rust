use hegel_flags::*;
#[test]
fn missing_snapshot_serves_every_fallback() {
    let c = Client::offline();
    let ctx = Context::new("a").unwrap();
    assert_eq!(
        c.bool_variation_detail("a", &ctx, true).reason,
        Reason::Error(ErrorKind::NotReady)
    );
    assert!(c.bool_variation("a", &ctx, true));
    assert_eq!(c.string_variation("a", &ctx, "test"), "test");
    assert_eq!(c.number_variation("a", &ctx, 42.), 42.);
    assert_eq!(c.json_variation("a", &ctx, Value::Null), Value::Null)
}
#[cfg(feature = "json")]
#[test]
fn file_source_loads_once() {
    let client = Client::from_ruleset_file("tests/fixtures/flags.json").unwrap();
    assert!(!client.bool_variation("checkout", &Context::new("a").unwrap(), true))
}
#[test]
fn credentials_never_display_the_secret() {
    let raw = format!("hegel_sdk_{}{}dsytdh", "0".repeat(26), "a".repeat(52));
    let key = SdkKey::parse(&raw).unwrap();
    assert!(!format!("{key:?} {key}").contains("aaa"));
    assert!(SdkKey::parse(&raw.replace('h', "x")).is_err());
    assert!(SdkKey::parse(&raw.replace("dsytdh", "000000")).is_err())
}
