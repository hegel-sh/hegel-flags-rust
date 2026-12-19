use hegel_flags_eval::*;
#[test]
fn the_subject_key_cannot_be_shadowed() {
    assert_eq!(
        Context::new("a")
            .unwrap()
            .with("key", "b")
            .attribute(&AttributeName::key()),
        Some(&"a".into())
    );
    assert!(Context::new("  ").is_err());
}
#[test]
fn invalid_variations_are_rejected() {
    assert!(Value::number(f64::NAN).is_err());
    assert!(Variations::new(FlagKind::Boolean, vec![false.into(), true.into()]).is_err());
    assert!(Variations::new(FlagKind::Json, vec![Value::Null, "x".repeat(8191).into()]).is_err());
    assert!(Variations::new(FlagKind::Number, vec![1.into(), 1.0.into()]).is_err());
}
#[test]
fn rollouts_cover_exactly_one_hundred_percent() {
    assert!(Rollout::new(None, vec![(VariationIndex(0), Weight::new(99999).unwrap())]).is_err());
}
#[test]
fn separators_must_have_alphanumeric_neighbours() {
    for s in ["", "a.", "a..b", "a-_b", "1a", "aB"] {
        assert!(FlagKey::new(s).is_err())
    }
}
#[test]
fn increasing_a_rollout_keeps_existing_subjects() {
    let key = FlagKey::new("checkout").unwrap();
    let salt = Salt::new("k3j9q2m8x7c4v1b6").unwrap();
    let rollout = |n| {
        Rollout::new(
            None,
            vec![
                (VariationIndex(0), Weight::new(n).unwrap()),
                (VariationIndex(1), Weight::new(100000 - n).unwrap()),
            ],
        )
        .unwrap()
    };
    let (first, next) = (rollout(25000), rollout(50000));
    let mut count = 0;
    for i in 0..100000 {
        let b = first.bucket(&Context::new(i.to_string()).unwrap(), &key, &salt);
        if first.variation_for(b).0 == 0 {
            count += 1;
            assert_eq!(next.variation_for(b).0, 0)
        }
    }
    assert!((24500..=25500).contains(&count), "{count}");
}

#[test]
fn the_first_matching_rule_must_satisfy_every_clause() {
    let clause = |name, value: &str| {
        Clause::new(
            AttributeName::new(name).unwrap(),
            Operator::In,
            vec![Value::from(value)],
        )
        .unwrap()
    };
    let rule = Rule::new(
        RuleId::new("pro").unwrap(),
        vec![clause("plan", "pro"), clause("country", "BR")],
        Serve::Variation(VariationIndex(0)),
    )
    .unwrap();
    let ctx = Context::new("org").unwrap().with("plan", "pro");
    assert!(!rule.matches(&ctx));
    assert!(rule.matches(&ctx.with("country", "BR")));
}

#[test]
fn a_rule_cannot_serve_a_nonexistent_variation() {
    let clause = Clause::new(AttributeName::key(), Operator::In, vec!["a".into()]).unwrap();
    let rule = Rule::new(
        RuleId::new("r1").unwrap(),
        vec![clause],
        Serve::Variation(VariationIndex(2)),
    )
    .unwrap();
    let flag = FlagConfig::new(
        FlagKey::new("checkout").unwrap(),
        FlagKind::Boolean,
        Variations::new(FlagKind::Boolean, vec![true.into(), false.into()]).unwrap(),
        Salt::new("k3j9q2m8x7c4v1b6").unwrap(),
        1,
        FlagState::On,
        VariationIndex(1),
        vec![rule],
        Serve::Variation(VariationIndex(1)),
    );
    assert_eq!(flag, Err(InvalidFlag::Index));
}
