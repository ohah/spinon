use super::{Duration, RuntimeSession};
use crate::session::{RuntimeLayoutSnapshot, RuntimeLayoutState};
use spinon_render::{OpaqueCssSrgb, RuntimePaint};

const SOURCE: &str =
    include_str!("../../../../../tests/fixtures/css/c04/root-html-block-borders.html");

fn layout(source: &str) -> RuntimeLayoutSnapshot {
    let (session, _) = RuntimeSession::new_runtime_gpu_with_root_html(source)
        .expect("기본 HTML 문서를 읽을 수 있어야 합니다");
    let mut media = spinon_style::CssMediaEnvironment::MOBILE;
    media.color_scheme = spinon_style::CssColorScheme::Light;
    session
        .set_root_html_environment(360.0, 260.0, 1.0, media)
        .expect("문서 환경을 설정할 수 있어야 합니다");
    session.wait_for_layout_snapshot(Duration::from_secs(5))
}

#[test]
fn solid_edges_preserve_block_geometry_and_current_color() {
    let snapshot = layout(SOURCE);
    assert_eq!(snapshot.state, RuntimeLayoutState::Ready, "{snapshot:?}");
    let completed = snapshot.completed.unwrap();
    let scene = completed.render_snapshot.as_ref().unwrap();
    let opaque = |r, g, b| RuntimePaint::Opaque(OpaqueCssSrgb::new(r, g, b));
    for (fill, rect, widths, ink) in [
        (
            opaque(255, 255, 255),
            [24., 24., 280., 96.],
            [4., 8., 12., 16.],
            opaque(36, 72, 120),
        ),
        (
            opaque(167, 237, 214),
            [40., 28., 112., 48.],
            [8.; 4],
            opaque(16, 133, 107),
        ),
        (
            opaque(255, 221, 173),
            [24., 132., 280., 40.],
            [0., 0., 8., 0.],
            opaque(200, 62, 37),
        ),
    ] {
        let item = scene
            .boxes()
            .iter()
            .find(|b| b.paint() == fill)
            .expect("배경색으로 상자를 찾습니다");
        let frame = item.frame_css_px();
        assert_eq!([frame.x(), frame.y(), frame.width(), frame.height()], rect);
        let border = item.border();
        let edges = [border.top(), border.right(), border.bottom(), border.left()];
        assert_eq!(edges.map(|edge| edge.width_css_px()), widths, "{fill:?}");
        for (edge, width) in edges.into_iter().zip(widths) {
            assert_eq!(
                edge.paint(),
                if width == 0.0 {
                    RuntimePaint::None
                } else {
                    ink
                }
            );
        }
    }
}

#[test]
fn author_rule_preserves_single_side_color_and_suppresses_hidden_edges() {
    let source = SOURCE
        .replace("border:4px solid #244878;border-width:4px 8px 12px 16px;", "")
        .replace("</style>", "#panel{border-style:solid hidden hidden hidden;border-width:4px;border-top-color:#244878}</style>");
    let snapshot = layout(&source);
    assert_eq!(snapshot.state, RuntimeLayoutState::Ready, "{snapshot:?}");
    let completed = snapshot.completed.unwrap();
    let scene = completed.render_snapshot.as_ref().unwrap();
    let panel = scene
        .boxes()
        .iter()
        .find(|b| b.paint() == RuntimePaint::Opaque(OpaqueCssSrgb::new(255, 255, 255)))
        .unwrap();
    assert_eq!(
        panel.border().top().paint(),
        RuntimePaint::Opaque(OpaqueCssSrgb::new(36, 72, 120))
    );
    assert_eq!(panel.border().right().width_css_px(), 0.);
    assert_eq!(panel.border().bottom().width_css_px(), 0.);
    assert_eq!(panel.border().left().width_css_px(), 0.);
}

#[test]
fn paragraph_starts_inside_the_border_and_padding() {
    let source = SOURCE.replace(
        "color:#244878",
        "color:#244878;border:4px solid;padding:8px",
    );
    let snapshot = layout(&source);
    assert_eq!(snapshot.state, RuntimeLayoutState::Ready, "{snapshot:?}");
    let completed = snapshot.completed.unwrap();
    let scene = completed.render_snapshot.as_ref().unwrap();
    assert_eq!(scene.texts().len(), 1);
    let text = &scene.texts()[0];
    assert_eq!(
        [text.origin_x_css_px(), text.origin_y_css_px()],
        [36., 200.]
    );
}

#[test]
fn unsupported_borders_do_not_publish_a_partial_scene() {
    for rejected in [
        "4px solid red;border-image-repeat:round",
        "4px dashed red;border-image:linear-gradient(red, blue) 1",
    ] {
        let snapshot = layout(&SOURCE.replace("4px solid #244878", rejected));
        assert_eq!(snapshot.state, RuntimeLayoutState::Failed, "{rejected}");
        assert!(snapshot.completed.is_none(), "{rejected}");
        assert!(snapshot.error.is_some(), "{rejected}");
    }
}

#[test]
fn transparent_edges_keep_their_space_without_paint() {
    let snapshot = layout(&SOURCE.replace("solid #244878", "solid transparent"));
    assert_eq!(snapshot.state, RuntimeLayoutState::Ready, "{snapshot:?}");
    let completed = snapshot.completed.unwrap();
    let scene = completed.render_snapshot.as_ref().unwrap();
    let outer = scene
        .boxes()
        .iter()
        .find(|b| b.paint() == RuntimePaint::Opaque(OpaqueCssSrgb::new(255, 255, 255)))
        .unwrap();
    assert_eq!(outer.border().left().width_css_px(), 16.);
    assert_eq!(outer.border().left().paint(), RuntimePaint::None);
    let child = scene
        .boxes()
        .iter()
        .find(|b| b.border().left().width_css_px() == 8.)
        .unwrap();
    assert_eq!(child.frame_css_px().x(), 40.);
}

#[test]
fn inline_borders_join_different_colors_on_the_diagonal() {
    let inline = |style: &str| {
        let span = format!("<span style='{style}'>Spinon</span>");
        layout(&SOURCE.replace("Spinon 루트 HTML", &span))
    };
    let rects = |style: &str| {
        let snapshot = inline(style);
        let completed = snapshot.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        scene.texts()[0].rects().to_vec()
    };
    assert_eq!(rects("border:4px solid red").len(), 4);
    let mixed = rects("border:4px solid;border-color:red blue");
    // 모서리마다 두 색을 반씩 섞은 픽셀이 네 개 있다.
    let half = mixed.iter().filter(|item| {
        let color = item.color();
        [color.red(), color.green(), color.blue()] == [0.5, 0., 0.5]
    });
    assert_eq!(half.count(), 16);
}

#[test]
fn mixed_flow_applies_the_content_inset_only_once() {
    let mut positions = Vec::new();
    for decoration in ["", ";padding:8px;border:4px solid"] {
        let source = SOURCE
            .replace(
                "Spinon 루트 HTML",
                "Spinon<div style='height:10px'></div>HTML",
            )
            .replace("color:#244878", &format!("color:#244878{decoration}"));
        let snapshot = layout(&source);
        assert_eq!(snapshot.state, RuntimeLayoutState::Ready, "{snapshot:?}");
        let completed = snapshot.completed.unwrap();
        let scene = completed.render_snapshot.as_ref().unwrap();
        let text = &scene.texts()[0];
        let glyph = &text.glyphs()[0];
        positions.push([
            text.origin_x_css_px() + glyph.origin_x_px() as f32,
            text.origin_y_css_px() + glyph.baseline_y_px() as f32,
        ]);
    }
    assert_eq!(positions[1], [positions[0][0] + 12., positions[0][1] + 12.]);
}
