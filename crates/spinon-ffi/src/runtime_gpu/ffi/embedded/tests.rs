mod deferred;

use super::*;
use serde_json::json;

fn app_style(snapshot: &Snapshot) -> Result<Option<String>, &'static str> {
    document_styles(snapshot).map(|styles| styles.initial)
}

fn sample() -> (String, String, String) {
    let text = "export const label = '한글'".to_owned();
    let hex = hex_digest(&text);
    let id = format!("sha256:{hex}");
    let manifest = json!({
        "graphSchemaVersion":1, "applicationId":"example", "runtimeId":"dev", "snapshotId":"local:1",
        "target":{"platform":"ios","architecture":"arm64"},
        "features":[{"id":"main","entryChunkId":"app.js"}],
        "chunks":[{"id":"app.js","kind":"entry","moduleFormat":"esm","javascriptResourceId":"app.js","dependencies":[],"resourceIds":[]}],
        "resources":[{"id":"app.js","kind":"javascript","mediaType":"text/javascript","objectId":id}],
        "objects":[{"id":id,"sizeBytes":text.len()}]
    });
    (manifest.to_string(), hex, text)
}

fn styled(css: &[u8], change: impl FnOnce(&mut serde_json::Value)) -> Snapshot {
    let (manifest, hex, text) = sample();
    let mut model: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    let hash = hex_digest(css);
    let id = format!("sha256:{hash}");
    model["resources"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"app.css","kind":"stylesheet","mediaType":"text/css","objectId":id}));
    model["objects"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":id,"sizeBytes":css.len()}));
    model["chunks"][0]["resourceIds"] = json!(["app.css"]);
    change(&mut model);
    let manifest = model.to_string();
    let target = json!(["example", "dev", hex_digest(&manifest)]).to_string();
    let payload = json!([manifest, [[hex, text], [hash, [STANDARD.encode(css)]]]]).to_string();
    decode(target.as_bytes(), payload.as_bytes(), "ios").unwrap()
}

fn imported(rows: &[(&str, &str, &[&str])], direct: &[&str]) -> Snapshot {
    let (manifest, hex, text) = sample();
    let mut model: serde_json::Value = serde_json::from_str(&manifest).unwrap();
    let mut files = vec![json!([hex, text])];
    model["chunks"][0]["resourceIds"] = json!(direct);
    const FONT: &str = "spinon:///fonts/4168656d.ttf";
    if rows.iter().any(|(_, _, refs)| refs.contains(&FONT)) {
        let object = model["objects"][0]["id"].clone();
        model["resources"].as_array_mut().unwrap().push(json!({
            "id":FONT, "kind":"font", "mediaType":"font/ttf", "objectId":object
        }));
    }
    let mut pngs = std::collections::HashSet::new();
    for (id, css, children) in rows {
        for child in *children {
            if child.starts_with("spinon:///images/") && pngs.insert(*child) {
                let object = model["objects"][0]["id"].clone();
                model["resources"].as_array_mut().unwrap().push(json!({
                    "id":child,"kind":"image","mediaType":"image/png","objectId":object
                }));
            }
        }
        let hash = hex_digest(css.as_bytes());
        let key = format!("sha256:{hash}");
        let refs: Vec<_> = children
            .iter()
            .map(|child| {
                let kind = if *child == FONT || child.starts_with("spinon:///images/") {
                    "asset-url"
                } else {
                    "stylesheet-import"
                };
                json!({"kind":kind,"resourceId":child})
            })
            .collect();
        model["resources"].as_array_mut().unwrap().push(json!({
            "id":id,"kind":"stylesheet","mediaType":"text/css","objectId":key,"references":refs
        }));
        model["objects"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":key,"sizeBytes":css.len()}));
        files.push(json!([hash, css]));
    }
    let text = model.to_string();
    let target = json!(["example", "dev", hex_digest(&text)]).to_string();
    decode(
        target.as_bytes(),
        json!([text, files]).to_string().as_bytes(),
        "ios",
    )
    .unwrap()
}

#[test]
fn font_belongs_to_one_sheet_after_its_imports() {
    const FONT: &str = "spinon:///fonts/4168656d.ttf";
    const FACE: &str = "/* spinon:///fonts/4168656d.ttf */";
    const IMPORT: &str = "@import \"./a.css\";";
    let root = format!("{IMPORT}{FACE}");
    let build = |app: &str, links: &[&str], child: &str, assets: &[&str]| {
        app_style(&imported(
            &[("app.css", app, links), ("a.css", child, assets)],
            &["app.css"],
        ))
    };
    assert_eq!(
        build(&root, &["a.css", FONT], "a {}", &[]),
        Ok(Some(format!("a {{}}\n{FACE}")))
    );
    assert_eq!(
        build(IMPORT, &["a.css"], FACE, &[FONT]),
        Ok(Some(format!("{FACE}\n")))
    );
    for invalid in [
        build(&root, &[FONT, "a.css"], "a {}", &[]),
        build(&root, &["a.css"], "a {}", &[FONT]),
        build(&root, &["a.css", FONT], FACE, &[FONT]),
        build(&root, &["a.css", FONT], FACE, &[]),
        build(IMPORT, &["a.css"], "a {}", &[FONT]),
        build(IMPORT, &["a.css"], &FACE.repeat(2), &[FONT]),
        build(IMPORT, &["a.css"], FACE, &[FONT, FONT]),
    ] {
        assert!(invalid.is_err());
    }
}

#[test]
fn png_urls_need_their_own_style_edges_in_first_use_order() {
    let a = format!("spinon:///images/{}.png", "a".repeat(64));
    let b = format!("spinon:///images/{}.png", "b".repeat(64));
    let css = format!("p{{background-image:url(\"{a}\"),url(\"{b}\"),url(\"{a}\")}}");
    let single = |ids: &[&str]| app_style(&imported(&[("app.css", &css, ids)], &["app.css"]));
    assert_eq!(single(&[&a, &b]), Ok(Some(css.clone())));
    for refs in [
        &[b.as_str(), a.as_str()][..],
        &[a.as_str()][..],
        &[a.as_str(), b.as_str(), a.as_str()][..],
        &[],
    ] {
        assert!(single(refs).is_err());
    }
    let font = "spinon:///fonts/4168656d.ttf";
    let both = format!("/* {font} */{css}");
    let mixed = |refs: &[&str]| app_style(&imported(&[("app.css", &both, refs)], &["app.css"]));
    assert!(mixed(&[&a, &b, font]).is_ok());
    assert!(mixed(&[&a, font, &b]).is_err());
    for invalid in [
        format!("/* {css} */"),
        format!("p{{content:'{css}'}}"),
        css.replace("url(", "xurl("),
    ] {
        assert!(app_style(&imported(&[("app.css", &invalid, &[&a, &b])], &["app.css"])).is_err());
    }
    let top = "@import \"./base.css\";";
    let nested = |base: &[&str], root: &[&str]| {
        app_style(&imported(
            &[("app.css", top, root), ("base.css", &css, base)],
            &["app.css"],
        ))
    };
    assert!(
        nested(&[&a, &b], &["base.css"])
            .unwrap()
            .unwrap()
            .contains(&css)
    );
    assert!(nested(&[&b], &["base.css", &a]).is_err());
    assert!(nested(&[&a, &b], &["base.css", &a]).is_err());
}

#[test]
fn imports_apply_in_source_order_and_require_the_matching_graph_edges() {
    let direct = &["app.css"][..];
    let build = |css: &str, children: &[&str], direct: &[&str]| {
        imported(
            &[
                ("app.css", css, children),
                ("a.css", "@import \"./b.css\";a {}", &["b.css"]),
                ("b.css", "b {}", &[]),
                ("c.css", "c {}", &[]),
            ],
            direct,
        )
    };
    let input = "@import \"./a.css\";\r\n@import \"./c.css\";p {}";
    let order = ["a.css", "c.css"];
    assert_eq!(
        app_style(&build(input, &order, direct)).unwrap().unwrap(),
        "b {}\na {}\nc {}\np {}"
    );
    for snapshot in [
        build(input, &["c.css", "a.css"], direct),
        build(input, &order, &["app.css", "b.css"]),
        build(input, &["a.css", "c.css", "a.css"], direct),
        build(
            "@import \"./a.css\";@import \"./c.css\";@import \"./a.css\";",
            &order,
            direct,
        ),
        imported(
            &[
                ("app.css", "@import \"./a.css\";", &["a.css"]),
                ("a.css", "@import \"./app.css\";", &["app.css"]),
            ],
            direct,
        ),
        imported(&[("app.css", "@import \"./a.css\";", &[])], direct),
        imported(
            &[
                ("app.css", "@import \"./a.css\";", &["a.css"]),
                ("a.css", "p { background:URL(x) }", &[]),
            ],
            direct,
        ),
        imported(
            &[
                ("app.css", "@import \"./a.css\";", &["a.css"]),
                ("a.css", &" ".repeat(1_048_576), &[]),
            ],
            direct,
        ),
    ] {
        assert!(app_style(&snapshot).is_err());
    }
}

#[test]
fn style_needs_one_direct_entry_reference_and_a_supported_type() {
    const CSS: &[u8] = b"p { color: blue }";
    assert_eq!(
        app_style(&styled(CSS, |_| {})),
        Ok(Some("p { color: blue }".to_owned()))
    );
    for change in [
        |model: &mut serde_json::Value| model["resources"][1]["mediaType"] = json!("text/html"),
        |model: &mut serde_json::Value| model["resources"][1]["kind"] = json!("font"),
        |model: &mut serde_json::Value| {
            model["chunks"][0]["resourceIds"] = json!(["theme"]);
            model["resources"][1]["id"] = json!("theme");
        },
        |model: &mut serde_json::Value| {
            model["chunks"][0]["resourceIds"] = json!(["app.css", "app.css"])
        },
        |model: &mut serde_json::Value| {
            model["chunks"].as_array_mut().unwrap().push(json!({"id":"late","kind":"dynamic","moduleFormat":"esm","javascriptResourceId":"app.js","dependencies":[],"resourceIds":["app.css"]}));
            model["chunks"][0]["resourceIds"] = json!([]);
            model["chunks"][0]["dependencies"] =
                json!([{"specifier":"./late","kind":"dynamic","chunkId":"late"}]);
        },
        |model: &mut serde_json::Value| {
            model["resources"][1]["references"] =
                json!([{"kind":"stylesheet-import","resourceId":"app.css"}])
        },
    ] {
        assert!(app_style(&styled(CSS, change)).is_err());
    }
}

#[test]
fn font_needs_one_asset_reference_and_no_chunk_reference() {
    const FONT: &str = "spinon:///fonts/4168656d.ttf";
    let build = |direct: bool, edges: usize, mime: &str| {
        styled(b"p { font-family: Ahem }", |model| {
            // 여기는 참조만 검사한다. 바이트의 등록 가능 여부는 런타임에서 별도로 검증한다.
            let object = model["objects"][0]["id"].clone();
            model["resources"].as_array_mut().unwrap().push(json!({
                "id":FONT, "kind":"font", "mediaType":mime, "objectId":object
            }));
            model["resources"][1]["references"] =
                json!(vec![json!({"kind":"asset-url","resourceId":FONT}); edges]);
            if direct {
                model["chunks"][0]["resourceIds"] = json!(["app.css", FONT]);
            }
        })
    };
    assert_eq!(
        app_style(&build(false, 1, "font/ttf")),
        Ok(Some("p { font-family: Ahem }".to_owned()))
    );
    for sample in [
        build(true, 0, "font/ttf"),
        build(true, 1, "font/ttf"),
        build(false, 2, "font/ttf"),
        build(false, 1, "font/woff"),
    ] {
        assert!(app_style(&sample).is_err());
    }
}

#[test]
fn style_text_is_bounded_before_it_reaches_the_document() {
    for css in [
        b"\xff".as_slice(),
        b"",
        b"x\0y",
        b"</Style ",
        b"p { background: url(https://example.org/a.png) }",
        b"p { background: u\\72l(x) }",
        b"p { background: image-set('x.png' 1x) }",
        &vec![b' '; 1_048_577],
    ] {
        assert!(app_style(&styled(css, |_| {})).is_err());
    }
    assert!(app_style(&styled(&vec![b' '; 1_048_576], |_| {})).is_ok());
}

#[test]
fn embedded_boot_checks_target_manifest_and_all_objects_before_evaluation() {
    let (manifest, hex, text) = sample();
    let hash = hex_digest(&manifest);
    let target = |app: &str, runtime: &str| json!([app, runtime, hash]).to_string();
    let expected = target("example", "dev");
    let payload = json!([manifest, [[hex, text]]]).to_string();
    let load =
        |expected: &str, payload: &str, os| decode(expected.as_bytes(), payload.as_bytes(), os);
    let graph = load(&expected, &payload, "ios").unwrap();
    assert_eq!(graph.javascript("app.js"), Some(text.as_bytes()));
    assert_eq!(app_style(&graph), Ok(None));
    assert!(load(&expected, &payload, "android").is_err());
    assert!(load(&target("other", "dev"), &payload, "ios").is_err());
    assert!(load(&target("example", "old"), &payload, "ios").is_err());
    for bad in [
        json!([manifest, []]),
        json!([manifest, [[hex, ["*"]]]]),
        json!([manifest, [[hex, ["YQ==", "Yg=="]]]]),
        json!([manifest, [[hex, [STANDARD.encode([0xff, 0x01])]]]]),
        json!([manifest, [[hex, text], [hex, text]]]),
        json!([manifest, [[hex, text], ["unknown", "extra"]]]),
        json!([manifest, [[hex, "export const label = '변경'"]]]),
        json!([manifest, [[hex, "short"]]]),
        json!([format!("{manifest} "), [[hex, text]]]),
    ] {
        assert!(load(&expected, &bad.to_string(), "ios").is_err());
    }
}
