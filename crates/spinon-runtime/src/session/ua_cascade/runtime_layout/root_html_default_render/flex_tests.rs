#[path = "flex_tests/absolute.rs"]
mod absolute;
#[path = "flex_tests/auto_margins.rs"]
mod auto_margins;
#[path = "flex_tests/bidi_text.rs"]
mod bidi_text;
#[path = "flex_tests/block_intrinsic.rs"]
mod block_intrinsic;
#[path = "flex_tests/border_shapes.rs"]
mod border_shapes;
#[path = "flex_tests/box_baselines.rs"]
mod box_baselines;
#[path = "flex_tests/button_alignment.rs"]
mod button_alignment;
#[path = "flex_tests/buttons.rs"]
mod buttons;
#[path = "flex_tests/clip_path.rs"]
mod clip_path;
#[path = "flex_tests/clip_text.rs"]
mod clip_text;
#[path = "flex_tests/color_filters.rs"]
mod color_filters;
#[path = "flex_tests/color_schemes.rs"]
mod color_schemes;
#[path = "flex_tests/colors.rs"]
mod colors;
#[path = "flex_tests/container_size.rs"]
mod container_size;
#[path = "flex_tests/dashed_borders.rs"]
mod dashed_borders;
#[path = "flex_tests/device_scales.rs"]
mod device_scales;
#[path = "flex_tests/empty_inlines.rs"]
mod empty_inlines;
#[path = "flex_tests/generated_content.rs"]
mod generated_content;
#[path = "flex_tests/gradients.rs"]
mod gradients;
#[path = "flex_tests/grid.rs"]
mod grid;
#[path = "flex_tests/grid_auto_width.rs"]
mod grid_auto_width;
#[path = "flex_tests/grid_columns.rs"]
mod grid_columns;
#[path = "flex_tests/grid_fit_columns.rs"]
mod grid_fit_columns;
#[path = "flex_tests/grid_fit_rows.rs"]
mod grid_fit_rows;
#[path = "flex_tests/grid_groups.rs"]
mod grid_groups;
#[path = "flex_tests/grid_image_percent.rs"]
mod grid_image_percent;
#[path = "flex_tests/grid_intrinsic_columns.rs"]
mod grid_intrinsic_columns;
#[path = "flex_tests/grid_intrinsic_rows.rs"]
mod grid_intrinsic_rows;
#[path = "flex_tests/grid_minmax_columns.rs"]
mod grid_minmax_columns;
#[path = "flex_tests/grid_minmax_rows.rs"]
mod grid_minmax_rows;
#[path = "flex_tests/grid_png.rs"]
mod grid_png;
#[path = "flex_tests/grid_rows.rs"]
mod grid_rows;
#[path = "flex_tests/image_dimensions.rs"]
mod image_dimensions;
#[path = "flex_tests/image_edges.rs"]
mod image_edges;
#[path = "flex_tests/image_position.rs"]
mod image_position;
#[path = "flex_tests/image_ratio.rs"]
mod image_ratio;
#[path = "flex_tests/image_sampling.rs"]
mod image_sampling;
#[path = "flex_tests/images.rs"]
mod images;
#[path = "flex_tests/inline_absolute.rs"]
mod inline_absolute;
#[path = "flex_tests/inline_atoms.rs"]
mod inline_atoms;
#[path = "flex_tests/inline_boxes.rs"]
mod inline_boxes;
#[path = "flex_tests/inline_direction.rs"]
mod inline_direction;
#[path = "flex_tests/inline_png_cache.rs"]
mod inline_png_cache;
#[path = "flex_tests/inline_relative.rs"]
mod inline_relative;
#[path = "flex_tests/inline_white_space.rs"]
mod inline_white_space;
#[path = "flex_tests/inline_width.rs"]
mod inline_width;
#[path = "flex_tests/input_targets.rs"]
mod input_targets;
#[path = "flex_tests/intrinsic_height.rs"]
mod intrinsic_height;
#[path = "flex_tests/intrinsic_width.rs"]
mod intrinsic_width;
#[path = "flex_tests/line_breaks.rs"]
mod line_breaks;
#[path = "flex_tests/line_clamp.rs"]
mod line_clamp;
#[path = "flex_tests/line_hits.rs"]
mod line_hits;
#[path = "flex_tests/line_positions.rs"]
mod line_positions;
#[path = "flex_tests/lists.rs"]
mod lists;
#[path = "flex_tests/logical_properties.rs"]
mod logical_properties;
#[path = "flex_tests/nested.rs"]
mod nested;
#[path = "flex_tests/opacity.rs"]
mod opacity;
#[path = "flex_tests/outlines.rs"]
mod outlines;
#[path = "flex_tests/overflow_clip.rs"]
mod overflow_clip;
#[path = "flex_tests/overflow_size.rs"]
mod overflow_size;
#[path = "flex_tests/page_scroll.rs"]
mod page_scroll;
#[path = "flex_tests/paint_phases.rs"]
mod paint_phases;
#[path = "flex_tests/pixels.rs"]
mod pixels;
#[path = "flex_tests/raster.rs"]
mod raster;
#[path = "flex_tests/reset_rules.rs"]
mod reset_rules;
#[path = "flex_tests/resets.rs"]
mod resets;
#[path = "flex_tests/root_aspect_ratio.rs"]
mod root_aspect_ratio;
#[path = "flex_tests/root_elements.rs"]
mod root_elements;
#[path = "flex_tests/root_grid.rs"]
mod root_grid;
#[path = "flex_tests/root_text_align.rs"]
mod root_text_align;
#[path = "flex_tests/root_text_spacing.rs"]
mod root_text_spacing;
#[path = "flex_tests/root_text_wrap.rs"]
mod root_text_wrap;
#[path = "flex_tests/rounded_corners.rs"]
mod rounded_corners;
#[path = "flex_tests/scroll_boxes.rs"]
mod scroll_boxes;
#[path = "flex_tests/shadows.rs"]
mod shadows;
#[path = "flex_tests/stacking.rs"]
mod stacking;
#[path = "flex_tests/sticky.rs"]
mod sticky;
#[path = "flex_tests/text_decorations.rs"]
mod text_decorations;
#[path = "flex_tests/text_overflow.rs"]
mod text_overflow;
#[path = "flex_tests/text_transforms.rs"]
mod text_transforms;
#[path = "flex_tests/vertical_align.rs"]
mod vertical_align;
#[path = "flex_tests/visibility.rs"]
mod visibility;

use crate::host::HostDocumentBridge;
use crate::session::ua_cascade::author_stylesheets::collect_runtime_author_stylesheets;
use sha2::{Digest, Sha256};
use spinon_core::StyleRevision;
use spinon_layout::TextLayoutEngine;
use spinon_style::{CssViewport, StyloDocumentView};
use spinon_style_to_render::{CurrentLayoutInputs, build_runtime_render_snapshot};
use std::sync::Arc;

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c10/flex-anonymous-text.html"
));
const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/flex-anonymous-text.json"
));
const FONT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/resources/c15/Ahem.ttf"
));

fn render(input: &str) -> crate::RuntimeLayoutSnapshot {
    render_at_height(input, 650.)
}

fn render_at_height(input: &str, height: f32) -> crate::RuntimeLayoutSnapshot {
    let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(input).unwrap();
    session
        .set_root_html_environment(360., height, 1., spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    session.wait_for_layout_snapshot(std::time::Duration::from_secs(5))
}

fn scene_for(source: &str) -> spinon_render::RuntimeRenderSnapshot {
    scene_with_height(source, 400.)
}

fn prepared_html(
    source: &str,
    height_css_px: f32,
) -> (
    Arc<spinon_core::HostDocumentSnapshot>,
    spinon_core::HostNodeHandle,
    spinon_style::ComputedStyleSnapshot,
    super::Input,
) {
    prepared_html_on(source, screen(height_css_px, 1.))
}

/// 너비가 360px인 화면입니다.
fn screen(height_css_px: f32, device_scale_factor: f32) -> CssViewport {
    CssViewport {
        width_css_px: 360.,
        height_css_px,
        device_scale_factor,
        ..CssViewport::C04_FIXTURE
    }
}

fn prepared_html_on(
    source: &str,
    viewport: CssViewport,
) -> (
    Arc<spinon_core::HostDocumentSnapshot>,
    spinon_core::HostNodeHandle,
    spinon_style::ComputedStyleSnapshot,
    super::Input,
) {
    let mut prepared = prepared_html_without_markers(source, viewport);
    prepared.3.layout_markers().unwrap();
    prepared
}

fn prepared_html_without_markers(
    source: &str,
    viewport: CssViewport,
) -> (
    Arc<spinon_core::HostDocumentSnapshot>,
    spinon_core::HostNodeHandle,
    spinon_style::ComputedStyleSnapshot,
    super::Input,
) {
    let snapshot = Arc::new(
        HostDocumentBridge::new_with_root_html(source)
            .unwrap()
            .snapshot(),
    );
    let root = snapshot.root_children().next().unwrap();
    let view = StyloDocumentView::new_root_html_shared(Arc::clone(&snapshot), root).unwrap();
    let sheets = collect_runtime_author_stylesheets(&snapshot).unwrap();
    let mut styles = spinon_style::compute_runtime_root_html_text_paint_cascade_with_stylesheets(
        &view,
        &sheets,
        viewport,
        StyleRevision::INITIAL,
    )
    .unwrap();
    let generated = super::generated::insert(&snapshot, &mut styles);
    let snapshot = generated.unwrap_or(snapshot);
    let mut input = super::prepare(
        &snapshot,
        root,
        &styles,
        &mut spinon_image::InlinePngCache::default(),
    )
    .unwrap();
    let device_scale_factor = input.engine.device_scale_factor();
    input.engine = TextLayoutEngine::new_without_system_fonts();
    input
        .engine
        .set_device_scale_factor(device_scale_factor)
        .unwrap();
    input.engine.register_font("Ahem", FONT).unwrap();
    // 비교 대상 아래에 있는 앱 이름의 한글에만 대체 글꼴이 필요하다.
    input
        .engine
        .register_font(
            "Noto Sans KR",
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../tests/fixtures/resources/c15/c15-3/NotoSansKR-VF.ttf"
            )),
        )
        .unwrap();
    for (&id, style) in &mut input.paragraph_styles {
        let node = snapshot.node(input.node_handles[&id]).unwrap();
        let is_app =
            matches!(node.kind(), spinon_core::HostNodeKind::Element(e) if e.local_name()=="main");
        style.font_family = if is_app { "Noto Sans KR" } else { "Ahem" }.into();
    }
    (snapshot, root, styles, input)
}

fn scene_with_height(source: &str, height_css_px: f32) -> spinon_render::RuntimeRenderSnapshot {
    scene_on(source, screen(height_css_px, 1.))
}

fn scene_on(source: &str, viewport: CssViewport) -> spinon_render::RuntimeRenderSnapshot {
    let (snapshot, root, styles, input) = prepared_html_on(source, viewport);
    let output = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &snapshot,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .unwrap();
    let current =
        CurrentLayoutInputs::for_host_document(&snapshot, StyleRevision::INITIAL, viewport);
    let scene = build_runtime_render_snapshot(&snapshot, root, &output, current).unwrap();
    super::attach(&snapshot, root, &output, &input, None, scene).unwrap()
}

/// 글자를 그리는 기준선이 Chrome과 같은 픽셀인지 확인한다. 화면의 배율은 1이다.
///
/// Chrome은 소수점이 있는 기준선을 가장 가까운 픽셀에 맞추고, 반 픽셀은 아래로 맞춘다.
fn assert_glyph_baseline(
    text: &spinon_render::RuntimeRenderText,
    glyph: &spinon_render::RuntimeGlyphBitmap,
    expected: &serde_json::Value,
    label: &str,
) {
    let actual = f64::from(text.origin_y_css_px()) + f64::from(glyph.baseline_y_px());
    let pixel = (expected.as_f64().unwrap() + 0.5).floor();
    assert_eq!(actual, pixel, "{label} {expected}");
}

/// 장면의 상자는 그리는 순서로 들어 있다. Chrome 기준과 비교할 때는 문서 순서로 늘어놓는다.
fn document_boxes(
    scene: &spinon_render::RuntimeRenderSnapshot,
) -> Vec<spinon_render::RuntimeRenderBox> {
    let mut boxes = scene.boxes().to_vec();
    boxes.sort_by_key(|item| item.node_id());
    boxes
}

#[test]
fn flex_text_runs_and_sibling_positions_match_chrome() {
    let reference: serde_json::Value = serde_json::from_str(REFERENCE).unwrap();
    let hash = |input: &[u8]| {
        Sha256::digest(input)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    assert_eq!(reference["inputSha256"], hash(HTML.as_bytes()));
    assert_eq!(reference["fontSha256"], hash(FONT));
    for (case, width) in [("narrow", 86), ("wide", 168), ("narrow", 86)] {
        let scene = scene_for(&HTML.replace("width:86px", &format!("width:{width}px")));
        let sample = &reference[case];
        let boxes = document_boxes(&scene);
        let elements = boxes
            .iter()
            .filter(|b| b.anonymous_text_owner().is_none())
            .collect::<Vec<_>>();
        let anonymous = boxes
            .iter()
            .filter(|b| b.anonymous_text_owner().is_some())
            .collect::<Vec<_>>();
        assert_eq!(elements.len(), 14);
        assert_eq!(anonymous.len(), 6);
        for expected in 0..11 {
            let r = elements[expected + 2].frame_css_px();
            let bounds: [f32; 4] =
                serde_json::from_value(sample["frames"][expected].clone()).unwrap();
            assert_eq!(
                [r.x(), r.y(), r.width(), r.height()],
                bounds,
                "{case} {expected}"
            );
        }
        for (i, (run, owner)) in [(0, 2), (2, 2), (4, 6), (5, 6), (6, 8), (7, 10)]
            .into_iter()
            .enumerate()
        {
            let b = anonymous[i];
            let frame = b.frame_css_px();
            let ranges = sample["runs"][run]["lines"].as_array().unwrap();
            let first = &ranges[0];
            let left = first[0].as_f64().unwrap() as f32;
            let y = first[1].as_f64().unwrap() as f32;
            let expected_width = match i {
                0 => 40.,
                4 if case == "narrow" => 26.,
                4 => 60.,
                _ => 20.,
            };
            assert_eq!(frame.width(), expected_width, "{case} {i}");
            assert_eq!(frame.x(), left);
            assert_eq!(sample["runs"][run]["hits"][0], sample["runs"][run]["owner"]);
            assert_eq!(b.anonymous_text_owner(), Some(elements[owner].node_id()));
            assert_eq!(
                scene
                    .hit_test_css_point(left + 5., y + 5.)
                    .unwrap()
                    .node_id(),
                elements[owner].node_id()
            );
            let text = scene
                .texts()
                .iter()
                .find(|t| t.node_id() == b.node_id())
                .unwrap();
            assert_eq!(text.origin_x_css_px(), left);
            let glyph = text.glyphs().first().unwrap();
            let line_top = text.origin_y_css_px() + (glyph.baseline_y_px() + glyph.top_px()) as f32;
            assert!((line_top - y).abs() <= 1., "{i} {line_top} {y}");
            if i == 0 {
                let next = &sample["runs"][1]["lines"][0];
                assert_eq!(text.glyphs().len(), 2);
                assert_eq!(
                    left + text.glyphs()[1].origin_x_px() as f32,
                    next[0].as_f64().unwrap() as f32
                );
            }
            if i == 4 {
                assert_eq!(text.glyphs().len(), 2);
                assert_eq!(
                    text.glyphs()[1].baseline_y_px() - glyph.baseline_y_px(),
                    24 * (ranges.len() as i32 - 1)
                );
            }
        }
    }
}

#[test]
fn nowrap_text_respects_the_container_clip_and_keeps_intrinsic_width() {
    let source = HTML.replace(
        "width:86px;",
        "width:40px;white-space:nowrap;overflow:hidden;",
    );
    let scene = scene_for(&source);
    let b = scene
        .boxes()
        .iter()
        .filter(|b| b.anonymous_text_owner().is_some())
        .nth(4)
        .unwrap();
    let text = scene
        .texts()
        .iter()
        .find(|t| t.node_id() == b.node_id())
        .unwrap();
    assert_eq!(text.glyphs().len(), 2);
    assert_eq!(
        text.glyphs()[0].baseline_y_px(),
        text.glyphs()[1].baseline_y_px()
    );
    assert_eq!(b.frame_css_px().width(), 60.);
    assert_eq!(text.clip_css_px().x().unwrap().max(), 56.);
    assert_ne!(
        scene.hit_test_css_point(62., 136.).map(|b| b.node_id()),
        b.anonymous_text_owner()
    );
}

#[test]
fn empty_flex_width_does_not_drop_overflowing_text() {
    let scene = scene_for(&HTML.replace("width:86px;", "width:0;"));
    let text = &scene.texts()[5];
    assert_eq!(text.glyphs().len(), 2);
    assert_eq!(text.origin_x_css_px(), 16.);
}

#[test]
fn nested_and_inline_siblings_keep_distinct_text_owners() {
    let scene = scene_for(&HTML.replace(
        r#"<div class="tile"></div>H</div>"#,
        r#"H<span>H</span><div style="display:flex">H</div>H</div>"#,
    ));
    let anonymous = scene
        .boxes()
        .iter()
        .filter_map(|b| b.anonymous_text_owner())
        .collect::<Vec<_>>();
    assert_eq!(anonymous.len(), 8);
    assert_eq!(anonymous[5], anonymous[7]);
    assert_ne!(anonymous[5], anonymous[6]);
    assert_eq!(scene.texts().len(), 11);
}

#[test]
fn preserved_spaces_widen_anonymous_text_but_do_not_make_items() {
    // 글자 하나의 너비와 높이는 10px이다. 태그 사이의 공백과 줄바꿈은 보존해도 항목이 되지 않는다.
    for display in ["flex", "grid;grid-template-columns:max-content max-content"] {
        for (white_space, item_x) in [("pre", 50.), ("pre-line", 40.), ("nowrap", 60.)] {
            let source = format!(
                "<!doctype html><html><body style=\"margin:0;font:400 10px/20px Ahem\">\
                 <div style=\"display:{display};white-space:{white_space}\">H  HH\nH\
                 <div>X</div> \n </div></body></html>"
            );
            let scene = scene_for(&source);
            let boxes = scene.boxes();
            let anonymous = boxes
                .iter()
                .filter(|item| item.anonymous_text_owner().is_some())
                .count();
            assert_eq!(anonymous, 1, "{display} {white_space}");
            let card = boxes
                .iter()
                .filter(|item| item.anonymous_text_owner().is_none())
                .find(|item| item.frame_css_px().width() == 10.)
                .unwrap();
            assert_eq!(card.frame_css_px().x(), item_x, "{display} {white_space}");
        }
    }
}
#[path = "flex_tests/transforms.rs"]
mod transforms;
#[path = "flex_tests/turned.rs"]
mod turned;
