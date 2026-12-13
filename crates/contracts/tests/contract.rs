use contracts::*;
use serde_json::{Value, json};
include!("../../../tests/capacity.rs");

fn refs(v: &Value, doc: &Value) {
    match v {
        Value::Object(obj) => {
            if let Some(r) = obj.get("$ref") {
                assert!(
                    doc.pointer(r.as_str().unwrap().strip_prefix('#').unwrap())
                        .is_some(),
                    "{r}"
                )
            }
            for child in obj.values() {
                refs(child, doc)
            }
        }
        Value::Array(a) => {
            for child in a {
                refs(child, doc)
            }
        }
        _ => {}
    }
}
#[test]
fn sync_and_resolve() {
    let doc = openapi();
    refs(&doc, &doc);
    assert_eq!(
        doc,
        serde_json::from_str::<Value>(include_str!("../../../contracts/openapi.json")).unwrap()
    );
    for o in OPS {
        let s = (o.output)();
        refs(&s, &s);
        let op = &doc["paths"][o.path()][o.method().to_lowercase()];
        assert_eq!(op["operationId"], o.id);
        if o.write {
            assert_eq!((o.input)()["properties"]["intent"]["maxLength"], 128);
        }
    }
    assert!(
        doc["components"]["schemas"]["Booking"]["properties"]
            .get("actor")
            .is_none()
    );
}
#[test]
fn published_samples() {
    let schema = json!(schemars::schema_for!(Published));
    assert_eq!(
        schema,
        serde_json::from_str::<Value>(include_str!(
            "../../../contracts/WorkshopPublished.v1.schema.json"
        ))
        .unwrap()
    );
    let valid: Value =
        serde_json::from_str(include_str!("../../../contracts/published.valid.json")).unwrap();
    let invalid: Value =
        serde_json::from_str(include_str!("../../../contracts/published.invalid.json")).unwrap();
    assert!(
        serde_json::from_value::<Published>(valid.clone())
            .unwrap()
            .valid()
    );
    for k in [
        "version",
        "capacity",
        "event_id",
        "workshop_id",
        "organizer",
        "title",
    ] {
        let mut v = valid.clone();
        v[k] = invalid[k].clone();
        assert!(!serde_json::from_value::<Published>(v).unwrap().valid());
        let prop = &schema["properties"][k];
        match k {
            "version" => assert_eq!(prop["const"], valid[k]),
            "capacity" => assert_eq!(prop["minimum"], 1),
            _ => assert_eq!(prop["minLength"], 1),
        }
    }
}
#[test]
/// Covers ENR-CAPACITY#seats
fn examples_and_codes() {
    let o = find("enroll").unwrap();
    for (_, allow, outcome, _) in examples() {
        let req = parse(
            o.id,
            json!({"workshop_id":"w","allow_waitlist":allow,"intent":" k "}),
        )
        .unwrap();
        assert_eq!(req.args()["intent"], "k");
        match outcome {
            "confirmed" | "waiting" => {
                serde_json::from_value::<Status>(json!(outcome)).unwrap();
            }
            code => assert!(
                o.errors
                    .contains(&serde_json::from_value::<Code>(json!(code)).unwrap())
            ),
        }
    }
}
#[test]
fn invalid_arguments() {
    for o in OPS.iter().filter(|o| o.write) {
        for arg in [
            json!({}),
            json!({"intent":" "}),
            json!({"intent":"★".repeat(129)}),
        ] {
            assert_eq!(parse(o.id, arg).unwrap_err(), Code::InvalidIntent)
        }
    }
    assert!(parse("get_workshop", json!({"workshop_id":" "})).is_err());
    assert!(
        parse(
            "create_draft",
            json!({"title":" ","intent":"test","capacity":1,"starts_at":20})
        )
        .is_err()
    );
    assert!(
        parse(
            "enroll",
            json!({"actor":"x","workshop_id":"w","allow_waitlist":false,"intent":"test"})
        )
        .is_err()
    );
    assert!(
        parse(
            "enroll",
            json!({"workshop_id":"w","allow_waitlist":false,"intent":"★".repeat(128)})
        )
        .is_ok()
    );
}
