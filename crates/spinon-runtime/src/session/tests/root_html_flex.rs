use super::{Duration, HostDocumentBridge, HostNodeKind, RuntimeSession};
use crate::session::RuntimeLayoutState;
use spinon_render::{OpaqueCssSrgb, RuntimePaint};
use std::collections::BTreeMap;

const SOURCE: &str = include_str!("../../../../../tests/fixtures/css/c04/root-html-flex.html");
const REFERENCE: &str =
    include_str!("../../../../../tests/fixtures/css/references/root-html-flex.json");

fn node_ids() -> BTreeMap<String, u64> {
    let document = HostDocumentBridge::new_with_root_html(SOURCE)
        .unwrap()
        .snapshot();
    let mut ids = BTreeMap::new();
    let mut stack = document.root_children().collect::<Vec<_>>();
    let attr = spinon_core::AttributeName::new(None, "id").unwrap();
    while let Some(handle) = stack.pop() {
        let node = document.node(handle).unwrap();
        if let HostNodeKind::Element(element) = node.kind()
            && let Some(id) = element.attribute(&attr)
        {
            assert!(
                ids.insert(id.to_string_lossy(), handle.id().get())
                    .is_none()
            );
        }
        stack.extend(document.children(handle).unwrap());
    }
    ids
}

#[test]
fn flex_layout_paint_and_hit_targets_match_chrome_after_resize() {
    use sha2::{Digest, Sha256};
    let reference: serde_json::Value = serde_json::from_str(REFERENCE).unwrap();
    assert_eq!(
        reference["inputSha256"],
        Sha256::digest(SOURCE)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
    let ids = node_ids();
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(SOURCE).unwrap();
    for (sample, width) in [(0, 360), (1, 324), (0, 360)] {
        let expected = &reference["samples"][sample];
        assert_eq!(expected["viewport"], serde_json::json!([width, 320, 1]));
        session
            .set_root_html_environment(
                width as f32,
                320.,
                1.,
                spinon_style::CssMediaEnvironment::MOBILE,
            )
            .unwrap();
        let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
        assert_eq!(
            layout.state,
            RuntimeLayoutState::Ready,
            "{:?}, {:?}",
            layout.error,
            session.ua_cascade_snapshot().error
        );
        let completed = layout.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        assert_eq!(scene.viewport_css_px().width(), width as f32);
        let rows = expected["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 14);
        assert_eq!(scene.boxes().len(), 16);
        assert_eq!(completed.frames.len(), 16);
        for row in rows {
            let id = row["id"].as_str().unwrap();
            let node = ids[id];
            let frame = completed.frames.iter().find(|f| f.node_id == node);
            let painted = scene.boxes().iter().find(|b| b.node_id().get() == node);
            if id == "hidden" {
                assert!(frame.is_none() && painted.is_none());
                continue;
            }
            let rect: [f32; 4] = serde_json::from_value(row["rect"].clone()).unwrap();
            let f = frame.unwrap();
            assert_eq!([f.x, f.y, f.width, f.height], rect, "{width} #{id}");
            let b = painted.unwrap();
            let r = b.frame_css_px();
            assert_eq!([r.x(), r.y(), r.width(), r.height()], rect, "{width} #{id}");
            let paint = if row["rgb"] == serde_json::json!([0, 0, 0, 0]) {
                RuntimePaint::None
            } else {
                let [r, g, b]: [u8; 3] = serde_json::from_value(row["rgb"].clone()).unwrap();
                RuntimePaint::Opaque(OpaqueCssSrgb::new(r, g, b))
            };
            assert_eq!(b.paint(), paint, "#{id}");
            let [x, y]: [f32; 2] = serde_json::from_value(row["pt"].clone()).unwrap();
            let hit = scene.hit_test_css_point(x, y).unwrap();
            assert_eq!(
                hit.node_id().get(),
                ids[row["hit"].as_str().unwrap()],
                "{width} #{id}"
            );
            if id == "row" {
                assert_eq!(b.border().left().width_css_px(), 4.);
                assert_eq!(
                    b.border().top().paint(),
                    RuntimePaint::Opaque(OpaqueCssSrgb::new(36, 72, 120))
                );
            }
        }
        let order = scene
            .boxes()
            .iter()
            .map(|b| b.node_id().get())
            .filter(|n| [ids["red"], ids["gold"], ids["navy"]].contains(n))
            .collect::<Vec<_>>();
        assert_eq!(order, [ids["gold"], ids["navy"], ids["red"]]);
        assert_eq!(scene.texts().len(), 2);
        assert!(
            scene
                .texts()
                .iter()
                .any(|t| t.node_id().get() == ids["label"] && !t.glyphs().is_empty())
        );
    }
}

fn measure(source: &str) -> crate::session::RuntimeLayoutSnapshot {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(source).unwrap();
    session
        .set_root_html_environment(360., 320., 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    session.wait_for_layout_snapshot(Duration::from_secs(5))
}

#[test]
fn inline_style_shrinks_flex_items_by_scaled_basis_without_moving_the_fixed_item() {
    let case = r##"<div id="shrink" style="display:flex;width:200px;height:32px;gap:8px">
  <div id="fixed" style="flex:0 0 72px;background-color:#ddedfe"></div>
  <div id="small" style="flex:0 1 90px;background-color:#0000ff"></div>
  <div id="smaller" style="flex:0 2 90px;background-color:#008000"></div>
</div>"##;
    let snapshot = measure(&SOURCE.replace("<body>", &format!("<body>{case}")));
    assert_eq!(
        snapshot.state,
        RuntimeLayoutState::Ready,
        "{:?}",
        snapshot.error
    );
    let completed = snapshot.completed.unwrap();
    let render = completed.render_snapshot.as_ref().unwrap();
    // Chrome 159는 소수 폭을 1/64 CSS px 단위로 표현한다.
    for (color, x, width) in [
        ([221, 237, 254], 0., 72.),
        ([0, 0, 255], 80., 67.328125),
        ([0, 128, 0], 155.328125, 44.671875),
    ] {
        let [r, g, b] = color;
        let rect = render
            .boxes()
            .iter()
            .find(|item| item.paint() == RuntimePaint::Opaque(OpaqueCssSrgb::new(r, g, b)))
            .unwrap()
            .frame_css_px();
        assert_eq!((rect.y(), rect.height()), (0., 32.));
        assert!(
            (f64::from(rect.x()) - x).abs() <= 1. / 64.
                && (f64::from(rect.width()) - width).abs() <= 1. / 64.,
            "{rect:?}"
        );
    }
}

#[test]
fn unsupported_flex_content_rejects_the_entire_scene() {
    for (from, to, code) in [
        (
            "<div id=\"row\">",
            "<div id=\"row\">텍스트",
            "unsupported_root_html_flex_text_item",
        ),
        (
            "<div id=\"row\">",
            "<div id=\"row\" style=\"white-space:pre\">",
            "unsupported_root_html_default_render_style",
        ),
        (
            "#row { height:",
            "#row { writing-mode:vertical-rl;height:",
            "cascade_failed",
        ),
        (
            "#row { height:",
            "#row { justify-items:center;height:",
            "unsupported_computed_value",
        ),
    ] {
        let changed = SOURCE.replace(from, to);
        assert_ne!(changed, SOURCE);
        let snapshot = measure(&changed);
        assert_eq!(snapshot.state, RuntimeLayoutState::Failed, "{to}");
        assert!(snapshot.completed.is_none());
        assert_eq!(snapshot.error.unwrap().code, code, "{to}");
    }
}
