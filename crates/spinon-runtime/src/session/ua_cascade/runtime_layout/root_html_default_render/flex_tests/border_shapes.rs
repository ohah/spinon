use serde_json::Value;
use spinon_render::{RuntimeBorder, RuntimeBorderSide, RuntimeBorderStyle};

use super::box_baselines::{compare_cases, compare_states};

const HTML: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/c22/root-html-border-shapes.html"
));
const SCENE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-border-shapes.json"
));
const CASES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-border-shapes-cases.json"
));
const PIXELS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/border-pixels.json"
));

const CHANGE: (&str, &str) = (
    r#"<nav id="arrow">"#,
    r#"<nav id="arrow" style="border-color:#c9507a transparent transparent">"#,
);

#[test]
fn horizontal_rules_match_boxes_and_text_positions() {
    let scene: Value = serde_json::from_str(SCENE).unwrap();
    compare_cases(HTML, CASES, 308, |item| {
        let table = |name: &str, key: &str| {
            let text = scene[name][item[key].as_str().unwrap()].as_str();
            text.unwrap()
        };
        let card = format!(
            r#"<div class="card" style="{};{};{}">{}</div>"#,
            table("aligns", "align"),
            table("directions", "direction"),
            table("sizes", "size"),
            table("contents", "content"),
        );
        let mark = r#"<div style="width:20px;height:20px"></div>"#;
        let layout = table("layouts", "layout");
        format!(r#"<div><div style="{layout}">{card}{mark}</div></div>"#)
    });
}

#[test]
fn flipped_arrow_keeps_every_box_in_place() {
    assert_eq!(HTML.matches(CHANGE.0).count(), 1);
    let changed = HTML.replace(CHANGE.0, CHANGE.1);
    let measured = |name: &str| matches!(name, "figure" | "hr" | "p" | "nav" | "aside");
    compare_states(HTML, &changed, SCENE, measured, &[0, 1, 2, 3, 4]);
}

fn widths(border: RuntimeBorder) -> [f32; 4] {
    [border.top(), border.right(), border.bottom(), border.left()]
        .map(RuntimeBorderSide::width_css_px)
}

/// 픽셀을 비교한 테두리를 스타일로 써도 같은 너비와 모양, 색이 장면에 들어가는지 확인한다.
#[test]
fn computed_borders_reach_the_scene() {
    let reference: Value = serde_json::from_str(PIXELS).unwrap();
    let cases = reference["cases"].as_array().unwrap();
    for cases in cases.chunks(200) {
        let boxes: String = cases
            .iter()
            .map(|case| {
                let list = |key: &str, unit: &str| {
                    let sides = case["sides"].as_array().unwrap().iter();
                    let values = sides.map(|side| side[key].to_string().replace('"', "") + unit);
                    values.collect::<Vec<_>>().join(" ")
                };
                format!(
                    r#"<div style="color:#c9507a;box-sizing:border-box;width:{}px;height:{}px;border-width:{};border-style:{};border-color:{}"></div>"#,
                    case["size"][0], case["size"][1], list("width", "px"), list("style", ""), list("color", "")
                )
            })
            .collect();
        let scene = super::scene_with_height(
            &format!(
                r#"<!doctype html><html><body>{boxes}<main id="app">Spinon 루트 HTML</main></body></html>"#
            ),
            9_000.,
        );
        let boxes: Vec<_> = scene
            .boxes()
            .iter()
            .filter(|item| widths(item.border()) != [0.; 4])
            .collect();
        let visible = cases.iter().filter(|case| {
            let mut sides = case["sides"].as_array().unwrap().iter();
            sides.any(|side| side["style"] != "none" && side["width"] != 0)
        });
        let visible: Vec<_> = visible.collect();
        assert_eq!(boxes.len(), visible.len());
        for (item, case) in boxes.iter().zip(visible) {
            let border = item.border();
            let sides = [border.top(), border.right(), border.bottom(), border.left()];
            for (side, expected) in sides.into_iter().zip(case["sides"].as_array().unwrap()) {
                let width = expected["width"].as_f64().unwrap() as f32;
                if expected["style"] == "none" || width == 0. {
                    assert_eq!(side, RuntimeBorderSide::none(), "{case}");
                    continue;
                }
                assert_eq!(side.width_css_px(), width, "{case}");
                let name = format!("{:?}", side.style()).to_lowercase();
                assert_eq!(name, expected["style"], "{case}");
                let color = side
                    .paint()
                    .color()
                    .map_or("transparent".to_owned(), |color| {
                        let channels = [color.red(), color.green(), color.blue(), color.alpha()];
                        let bytes = channels.map(|channel| (channel * 255.).round() as u8);
                        let [red, green, blue, alpha] = bytes;
                        let opaque = format!("#{red:02x}{green:02x}{blue:02x}");
                        if alpha == 255 {
                            opaque
                        } else {
                            format!("{opaque}{alpha:02x}")
                        }
                    });
                // 색을 정하지 않은 입체 테두리는 글자의 색을 쓰지 않는다.
                let is_shaded = matches!(name.as_str(), "groove" | "ridge" | "inset" | "outset");
                let expected = match expected["color"].as_str().unwrap() {
                    "currentcolor" if is_shaded => "#eeeeee",
                    "currentcolor" => "#c9507a",
                    color => color,
                };
                assert_eq!(color, expected, "{case}");
            }
        }
    }
}

#[test]
fn inline_boxes_use_the_same_corners() {
    let style = "font-family:Ahem;border:solid transparent;border-width:6px 4px;border-bottom-color:#c9507a";
    let html = |display: &str| {
        format!(
            r#"<!doctype html><html><body style="margin:0"><p style="margin:0;font-family:Ahem;font-size:20px;line-height:40px"><span style="display:{display};{style}">HH</span></p><main id="app">Spinon 루트 HTML</main></body></html>"#
        )
    };
    let scene = super::scene_for(&html("inline"));
    let text = &scene.texts()[0];
    let rects = text.rects();
    // 투명한 세 변은 그리지 않고, 아래 변은 두 모서리에서 대각선으로 깎인다.
    let total: f64 = rects
        .iter()
        .map(|item| {
            let rect = item.rect_css_px();
            f64::from(rect.width() * rect.height() * item.color().alpha())
        })
        .sum();
    // 너비 48px, 높이 6px에서 밑변이 4px인 삼각형 두 개를 뺀 넓이
    assert!(
        (total - (48. * 6. - 2. * 4. * 6. / 2.)).abs() < 0.01,
        "{total}"
    );
    let left = |row: f32| {
        let bottom = rects.iter().map(|item| {
            let rect = item.rect_css_px();
            rect.y() + rect.height()
        });
        let y = bottom.fold(f32::MIN, f32::max) - row;
        let on_row = rects.iter().filter(|item| {
            let rect = item.rect_css_px();
            rect.y() <= y && y < rect.y() + rect.height()
        });
        on_row
            .map(|item| item.rect_css_px().x())
            .fold(f32::MAX, f32::min)
    };
    assert!(left(0.5) < left(5.5));
}

#[test]
fn wrapped_inline_borders_have_one_vertical_side_per_end() {
    let scene = super::scene_for(
        r#"<!doctype html><html><body style="margin:0"><p style="margin:0;width:60px;font-family:Ahem;font-size:20px;line-height:40px"><span style="border:solid #c9507a;border-width:0 3px 0 5px">HH HH</span></p><main id="app">Spinon 루트 HTML</main></body></html>"#,
    );
    let sides: Vec<_> = scene.texts()[0]
        .rects()
        .iter()
        .map(|item| {
            let rect = item.rect_css_px();
            [rect.x(), rect.width()]
        })
        .collect();
    // 첫 줄에는 왼쪽 테두리만, 둘째 줄에는 오른쪽 테두리만 있다.
    assert_eq!(sides, [[0., 5.], [40., 3.]]);
}

/// 배율을 정한 화면에서 만든 장면입니다.
fn scene_at_scale(html: &str, scale: f32) -> spinon_render::RuntimeRenderSnapshot {
    let (session, _) = crate::RuntimeSession::new_runtime_gpu_with_root_html(html).unwrap();
    session
        .set_root_html_environment(360., 780., scale, spinon_style::CssMediaEnvironment::MOBILE)
        .unwrap();
    let layout = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
    let completed = layout.completed.expect("장면을 만들어야 합니다");
    completed.render_snapshot.as_ref().unwrap().clone()
}

#[test]
fn border_widths_are_floored_to_device_pixels() {
    let reference: Value = serde_json::from_str(PIXELS).unwrap();
    let widths = reference["borderWidths"].as_array().unwrap();
    let boxes: String = widths
        .iter()
        .map(|width| {
            format!(
                r#"<p style="width:0;height:4px;border-left:{} solid"></p>"#,
                width.as_str().unwrap()
            )
        })
        .collect();
    let html = format!(
        r#"<!doctype html><html><body>{boxes}<main id="app">Spinon 루트 HTML</main></body></html>"#
    );
    for expected in reference["widths"].as_array().unwrap() {
        let scale = expected["scale"].as_f64().unwrap();
        let scene = scene_at_scale(&html, scale as f32);
        let actual: Vec<_> = scene
            .boxes()
            .iter()
            .filter(|item| item.border().left().width_css_px() > 0.)
            .map(|item| {
                let width = item.border().left().width_css_px();
                // 배치한 상자의 너비도 테두리와 같다.
                assert_eq!(item.frame_css_px().width(), width);
                (f64::from(width) * scale * 1000.).round() / 1000.
            })
            .collect();
        let expected: Vec<f64> = serde_json::from_value(expected["pixels"].clone()).unwrap();
        assert_eq!(actual, expected, "배율 {scale}");
    }
}

#[test]
fn rules_have_a_default_border() {
    let scene = super::scene_for(
        r#"<!doctype html><html><body><hr><main id="app">Spinon 루트 HTML</main></body></html>"#,
    );
    let rule = scene
        .boxes()
        .iter()
        .find(|item| item.border().top().style() == RuntimeBorderStyle::Inset)
        .unwrap();
    assert_eq!(widths(rule.border()), [1.; 4]);
    assert_eq!(rule.frame_css_px().height(), 2.);
}

#[test]
fn unsupported_borders_do_not_publish_a_scene() {
    for (content, supported) in [
        (r#"<div style="border:3px double #f00">가</div>"#, true),
        (
            r#"<div style="border:3px solid rgba(0,0,0,.4)">가</div>"#,
            true,
        ),
        (r#"<div style="border:3px dotted #f00">가</div>"#, false),
        (r#"<div style="border:3px dashed #f00">가</div>"#, false),
        (r#"<div style="border:0 dashed #f00">가</div>"#, true),
        ("<hr>", true),
        ("<hr noshade>", false),
        (r#"<hr width="50%">"#, false),
        (r#"<hr color="red" hidden>"#, true),
    ] {
        let html = format!(
            r#"<!doctype html><html><body>{content}<main id="app">Spinon 루트 HTML</main></body></html>"#
        );
        let layout = super::render(&html);
        assert_eq!(
            layout.state == crate::RuntimeLayoutState::Failed,
            !supported,
            "{content} {:?}",
            layout.error
        );
    }
}
