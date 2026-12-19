use hegel_flags::*;
#[test]
fn changes_apply_immediately_to_all_clones() {
    let data = TestData::new();
    let c = Client::from_test_data(&data);
    let pro = Context::new("a").unwrap().with("plan", "pro");
    let free = Context::new("b").unwrap();
    data.flag("x")
        .serve_when("plan", ["pro"], true)
        .otherwise(false);
    assert!(c.clone().bool_variation("x", &pro, false));
    assert!(!c.bool_variation("x", &free, true));
    data.flag("x").off();
    assert!(!c.bool_variation("x", &pro, true));
    data.flag("x").on();
    assert!(c.bool_variation("x", &pro, false));
    data.flag("x").serve("hello");
    assert_eq!(
        c.bool_variation_detail("x", &pro, false).reason,
        Reason::Error(ErrorKind::WrongType)
    );
    assert_eq!(c.string_variation("x", &pro, ""), "hello");
    data.flag("x").serve(42);
    assert_eq!(c.number_variation("x", &pro, 0.), 42.);
    data.flag("x").serve(Value::Array(vec![]));
    assert_eq!(
        c.json_variation("x", &pro, Value::Null),
        Value::Array(vec![])
    )
}
