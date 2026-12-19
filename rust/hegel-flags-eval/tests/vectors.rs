#![cfg(feature = "json")]
use hegel_flags_eval::*;
use serde_json::{json, Value as Json};
fn placement(p: Placement) -> Option<u32> {
    match p {
        Placement::Fixed => None,
        Placement::InRollout { bucket } => Some(bucket.get()),
    }
}
fn reason(r: Reason) -> Json {
    let (mut result, b) = match r {
        Reason::Off => return json!({"kind":"off"}),
        Reason::Error(e) => {
            return json!({"kind":"error","error":match e{ErrorKind::FlagNotFound=>"flag_not_found",ErrorKind::MalformedFlag=>"malformed_flag",ErrorKind::Unsupported=>"unsupported",_=>panic!()}})
        }
        Reason::Default { placement: p } => (json!({"kind":"default"}), placement(p)),
        Reason::RuleMatch {
            index,
            id,
            placement: p,
        } => (
            json!({"kind":"rule_match","index":index,"id":id.as_str()}),
            placement(p),
        ),
    };
    if let Some(b) = b {
        result["bucket"] = json!(b)
    }
    result
}
#[test]
fn every_published_vector_matches() {
    let mut count = 0;
    for entry in std::fs::read_dir("../../spec/vectors").unwrap() {
        let path = entry.unwrap().path();
        if !path.ends_with("README.md") && path.extension().is_some_and(|e| e == "json") {
            let v: Json = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            if path.ends_with("bucket.json") {
                for row in v.as_array().unwrap() {
                    let b = Bucket::of(
                        &FlagKey::new(row["flagKey"].as_str().unwrap()).unwrap(),
                        &Salt::new(row["salt"].as_str().unwrap()).unwrap(),
                        BucketValue::from_attribute(Some(&row["value"].clone().into())),
                    );
                    assert_eq!(b.get(), row["bucket"]);
                    count += 1
                }
                continue;
            }
            let set = Ruleset::from_json(v["ruleset"].to_string().as_bytes()).unwrap();
            assert_eq!(set, Ruleset::from_json(&set.to_json()).unwrap());
            for c in v["cases"].as_array().unwrap() {
                let mut ctx = Context::new(c["context"]["key"].as_str().unwrap()).unwrap();
                for (k, v) in c["context"]["attributes"].as_object().unwrap() {
                    ctx = ctx.with(k, Value::from(v.clone()))
                }
                let result =
                    set.evaluate(&FlagKey::new(c["flag"].as_str().unwrap()).unwrap(), &ctx);
                assert_eq!(
                    result.value,
                    Value::from(c["expect"]["value"].clone()),
                    "{path:?}"
                );
                assert_eq!(
                    json!(result.variation.map(|v| v.0)),
                    c["expect"]["variation"]
                );
                assert_eq!(reason(result.reason), c["expect"]["reason"], "{path:?}");
                count += 1;
            }
        }
    }
    println!("{count} cases");
    assert!(count >= 90)
}

#[test]
fn incompatible_envelopes_fail_before_flags_are_loaded() {
    for input in [
        "{",
        r#"{"environment":"prod","format":"hegel.flags/v1"}"#,
        r#"{"version":1,"format":"hegel.flags/v1"}"#,
        r#"{"environment":"prod","version":1,"format":"hegel.flags/v2"}"#,
    ] {
        assert!(Ruleset::from_json(input.as_bytes()).is_err());
    }
}
