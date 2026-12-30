use super::{Snapshot, document_styles, styled};
use serde_json::{Value, json};

fn lazy(css: &[u8], change: impl FnOnce(&mut Value)) -> Snapshot {
    styled(css, |model| {
        model["resources"][1]["id"] = json!("later.css");
        model["chunks"][0]["resourceIds"] = json!([]);
        model["chunks"].as_array_mut().unwrap().push(json!({
            "id":"late","kind":"dynamic","moduleFormat":"esm","javascriptResourceId":"app.js",
            "dependencies":[],"resourceIds":["later.css"]
        }));
        model["chunks"][0]["dependencies"] =
            json!([{"kind":"dynamic","specifier":"./late","chunkId":"late"}]);
        change(model);
    })
}

#[test]
fn shared_roots_need_no_initial_sheet() {
    let snapshot = lazy(b"p{}", |m| {
        let mut other = m["chunks"][1].clone();
        other["id"] = json!("also");
        m["chunks"].as_array_mut().unwrap().push(other);
        m["chunks"][0]["dependencies"]
            .as_array_mut()
            .unwrap()
            .push(json!({"kind":"dynamic","specifier":"./also","chunkId":"also"}));
    });
    let plan = document_styles(&snapshot).unwrap();
    assert!(plan.initial.is_none());
    assert_eq!(plan.deferred.len(), 1);
    assert_eq!(plan.deferred["later.css"], "p{}");
}

#[test]
fn a_deferred_owner_cannot_also_be_eager_or_repeat_a_root() {
    for snapshot in [
        lazy(b"p{}", |m| {
            m["chunks"][1]["resourceIds"] = json!(["later.css", "later.css"])
        }),
        lazy(b"p{}", |m| {
            m["chunks"][0]["resourceIds"] = json!(["later.css"])
        }),
        lazy(b"p{}", |m| {
            m["chunks"][0]["dependencies"][0]["kind"] = json!("static")
        }),
        lazy(b"p{}", |m| {
            m["chunks"][0]["dependencies"]
                .as_array_mut()
                .unwrap()
                .push(json!({"kind":"static","specifier":"./static","chunkId":"late"}))
        }),
        lazy(b"p{}", |m| {
            register(m);
            m["chunks"][0]["dependencies"] = json!([]);
        }),
        lazy(b"p{}", |m| {
            register(m);
            m["chunks"][0]["dependencies"] = json!([]);
            m["chunks"][1]["dependencies"] =
                json!([{"kind":"dynamic","specifier":"./self","chunkId":"late"}]);
        }),
        lazy(b"p{}", |m| {
            register(m);
            m["chunks"][0]["dependencies"]
                .as_array_mut()
                .unwrap()
                .push(json!({"kind":"static","specifier":"./static","chunkId":"late"}));
        }),
    ] {
        assert!(document_styles(&snapshot).is_err());
    }
}

fn register(m: &mut Value) {
    m["chunks"][1]["kind"] = json!("entry");
    m["features"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"second","entryChunkId":"late"}));
}

#[test]
fn registered_dynamic_feature_stays_out_of_the_main_style() {
    let snapshot = lazy(b"p{}", register);
    assert_eq!(snapshot.entry("second"), Some("late"));
    let plan = document_styles(&snapshot).unwrap();
    assert!(plan.initial.is_none());
    assert_eq!(plan.deferred["later.css"], "p{}");
    assert!(document_styles(&lazy(b"@invalid", register)).is_err());
    let loop_to_main = lazy(b"p{}", |m| {
        register(m);
        m["chunks"][1]["dependencies"] =
            json!([{"kind":"dynamic","specifier":"./home","chunkId":"app.js"}]);
        m["chunks"][0]["resourceIds"] = json!(["later.css"]);
    });
    assert!(document_styles(&loop_to_main).is_err());
}

#[test]
fn unused_code_cannot_hide_invalid_styles() {
    for css in [
        b"\xFF".as_slice(),
        b"p{color:\0}",
        b"</style>",
        b"@import \"./absent.css\";",
        b"p{background:url(\"other.png\")}",
    ] {
        assert!(document_styles(&lazy(css, |_| {})).is_err());
    }
    let mut bytes = vec![b' '; 1_048_576];
    assert!(document_styles(&lazy(&bytes, |_| {})).is_ok());
    bytes.push(b' ');
    assert!(document_styles(&lazy(&bytes, |_| {})).is_err());
}
