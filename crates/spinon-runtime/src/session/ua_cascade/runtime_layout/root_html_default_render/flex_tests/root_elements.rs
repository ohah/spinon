use serde_json::Value;

use super::box_baselines::{compare_cases, compare_states, render};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c04/root-html-elements.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-elements.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-elements-cases.json"
));

/// 알림을 보이고 모임 이름을 숨긴 문서입니다.
fn changed() -> String {
    let (notice, address) = (r#"<aside id="notice" hidden>"#, r#"<address id="address">"#);
    assert!(HTML.contains(notice) && HTML.contains(address));
    HTML.replace(notice, r#"<aside id="notice">"#)
        .replace(address, r#"<address id="address" hidden>"#)
}

#[test]
fn element_defaults_match_boxes_and_text_positions() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 2102, |item| {
        let table = |name: &str, key: &str| scene[name][item[key].as_str().unwrap()].as_str();
        let tag = item["tag"].as_str().unwrap();
        let (size, content) = (table("sizes", "size"), table("contents", "content"));
        let (size, content) = (size.unwrap(), content.unwrap());
        let card = format!(r#"<{tag} class="card" style="{size}">{content}</{tag}>"#);
        let mark = r#"<div style="width:20px;height:20px"></div>"#;
        let layout = table("layouts", "layout").unwrap();
        format!(r#"<div><div style="{layout}">{card}{mark}</div></div>"#)
    });
}

#[test]
fn hidden_attribute_change_moves_the_following_elements() {
    let measured = |name: &str| !matches!(name, "html" | "body" | "main");
    compare_states(HTML, &changed(), SCENE, measured, &[1, 2, 5, 8, 11, 12, 13]);
    let texts = |html: &str| render(html).2.texts().len();
    assert_eq!(texts(HTML), texts(&changed()));
}

#[test]
fn elements_and_attributes_that_would_look_different_are_reported() {
    let failure = |body: &str| {
        let layout = super::render(&format!("<!doctype html><html><body>{body}</body></html>"));
        layout
            .error
            .map(|error| (error.code.to_owned(), error.property))
    };
    let shown = [
        "<p dir='ltr'>H</p>",
        "<p title='t'>H</p>",
        "<x-card>H</x-card>",
        "<p hidden='until-found' style='display:none'>H</p>",
        "<noscript>H</noscript><datalist></datalist><dialog>H</dialog>",
    ];
    for body in shown {
        assert_eq!(failure(body), None, "{body}");
    }
    for (body, code, property) in [
        (
            "<details style='display:block'>H</details>",
            "element",
            "details",
        ),
        ("<dialog open>H</dialog>", "element", "dialog"),
        (
            "<input type='text' style='display:block'>",
            "element",
            "input",
        ),
        ("<p>H<a>H</a></p>", "inline_element", "a"),
        ("<p dir='AUTO'>H</p>", "attribute", "dir: AUTO"),
        ("<p>H<span dir='rtl'>H</span></p>", "attribute", "dir: rtl"),
        (
            "<p hidden='until-found'>H</p>",
            "attribute",
            "hidden: until-found",
        ),
        ("<p><abbr title='t'>H</abbr></p>", "attribute", "title: t"),
    ] {
        let code = format!("unsupported_visible_root_html_{code}");
        assert_eq!(
            failure(body),
            Some((code, Some(property.to_owned()))),
            "{body}"
        );
    }
}
