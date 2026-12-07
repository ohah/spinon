use super::*;
use std::time::Duration;

const TOPOLOGY_HEIGHT_BASE: usize = 320;
const MIXED_MINIMUM_HEIGHT_BASE: usize = 400;
const MIXED_LAYOUT_WIDTH_BASE: usize = 1280;

pub(super) fn topology_index(topology: &str) -> usize {
    match topology {
        "span2Six-forward" => 0,
        "span2Six-reverse" => 1,
        "span2Span3Six-forward" => 2,
        "span2Span3Six-reverse" => 3,
        other => panic!("unexpected C11.4 three-fit topology {other:?}"),
    }
}

pub(super) fn variant_items(variant: usize) -> &'static [(&'static str, u64, u64)] {
    match variant {
        0 => &[
            ("A", 2, 2),
            ("B", 3, 2),
            ("C", 4, 2),
            ("D", 5, 2),
            ("E", 6, 2),
        ],
        1 => &[
            ("E", 6, 2),
            ("D", 5, 2),
            ("C", 4, 2),
            ("B", 3, 2),
            ("A", 2, 2),
        ],
        2 => &[("A", 2, 2), ("B", 3, 2), ("C", 4, 3), ("D", 5, 3)],
        3 => &[("D", 5, 3), ("C", 4, 3), ("B", 3, 2), ("A", 2, 2)],
        _ => panic!("exactly four row-span variants exist"),
    }
}

pub(super) fn payload_text(id: &str) -> &'static str {
    match id {
        "A" => "AAAA BBBB CCCC DDDD EEEE FFFF",
        "B" => "AAAAAA BBBBB CCCC DDD",
        "C" => "AAAAA BBBB CCC DDDD",
        "D" => "AAAA BBB CCCCC DDDD",
        "E" => "AAA BBBB CCCCCC",
        other => panic!("unexpected three-fit text item {other:?}"),
    }
}

pub(super) fn variant_color(variant: usize, id: &str, payload: bool) -> OpaqueCssSrgb {
    let base = if payload {
        color_for_payload(id)
    } else {
        color_for_item(id)
    };
    OpaqueCssSrgb::new(
        base.red(),
        base.green(),
        base.blue() + u8::try_from(variant).expect("four topology colors fit in one channel"),
    )
}

pub(super) fn css_color(color: OpaqueCssSrgb) -> String {
    format!("rgb({},{},{})", color.red(), color.green(), color.blue())
}

pub fn source_for_track_list(track_list: &str) -> String {
    assert!(!track_list.trim().is_empty(), "track list is not empty");
    let mut style = format!(
        "* {{ box-sizing:border-box; }} html,body {{ margin:0; padding:0; }} \
         #grid {{ display:grid; width:40px; height:220px; grid-template-columns:40px; grid-template-rows:10px; grid-auto-rows:{}; grid-auto-flow:row; align-content:start; align-items:normal; justify-content:start; justify-items:normal; direction:ltr; overflow:visible; margin:0; padding:0; row-gap:0; column-gap:0; }} \
         #grid .item {{ display:block; width:auto; height:auto; min-height:0; margin:0; padding:0; overflow:visible; grid-column:1 / 2; }} \
         #grid .empty {{ min-height:0; height:10px; background-color:rgb(11,17,23); }} \
         #grid .payload {{ display:block; width:auto; height:auto; margin:0; padding:0; overflow:visible; font-family:monospace; font-size:10px; font-style:normal; font-weight:400; line-height:10px; letter-spacing:0; word-spacing:0; white-space:normal; word-break:normal; direction:ltr; }} \
         #grid .variant {{ display:none; }} \
         @media (prefers-color-scheme: dark) {{ #grid .variant {{ min-height:auto; }} }}",
        track_list
    );
    for variant in 0..4 {
        for id in ["A", "B", "C", "D", "E"] {
            style.push_str(&format!(
                "#grid .item[data-variant=\"{variant}\"][data-item=\"{id}\"] {{ background-color:{}; }} \
                 #grid .item[data-variant=\"{variant}\"][data-item=\"{id}\"] .payload[data-payload=\"{id}\"] {{ background-color:{}; }}",
                css_color(variant_color(variant, id, false)),
                css_color(variant_color(variant, id, true))
            ));
        }
    }
    for active_profile in 0..8 {
        let active_variant = active_profile / 2;
        let align = if active_profile % 2 == 0 {
            "start"
        } else {
            "stretch"
        };
        let viewport_height = TOPOLOGY_HEIGHT_BASE + active_profile;
        style.push_str(&format!("@media (min-height:{viewport_height}px) {{"));
        style.push_str(&format!("#grid {{ align-content:{align}; }}"));
        for variant in 0..4 {
            let display = if variant == active_variant {
                "block"
            } else {
                "none"
            };
            style.push_str(&format!(
                "#grid .variant[data-variant=\"{variant}\"] {{ display:{display}; }}"
            ));
        }
        style.push('}');
    }

    let mut children = String::from(
        "<div id=\"grid\"><div class=\"item empty\" data-item=\"empty\" style=\"grid-row:1 / 2\"></div>",
    );
    for variant in 0..4 {
        for (id, start, span) in variant_items(variant) {
            children.push_str(&format!(
                "<div class=\"item variant\" data-variant=\"{variant}\" data-item=\"{id}\" style=\"grid-row:{start} / span {span}\"><div class=\"payload\" data-payload=\"{id}\">{}</div></div>",
                payload_text(id)
            ));
        }
    }
    children.push_str("</div>");
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><style>{style}</style></head><body>{children}</body></html>"
    )
}

pub fn source_for_six_fit_mixed_minimum_track_list(track_list: &str) -> String {
    assert!(!track_list.trim().is_empty(), "track list is not empty");
    let mut style = format!(
        "* {{ box-sizing:border-box; }} html,body {{ margin:0; padding:0; }} \
         #grid {{ display:grid; width:40px; height:220px; grid-template-columns:40px; grid-template-rows:10px; grid-auto-rows:{}; grid-auto-flow:row; align-content:start; align-items:normal; justify-content:start; justify-items:normal; direction:ltr; overflow:visible; margin:0; padding:0; row-gap:0; column-gap:0; }} \
         #grid .item {{ display:block; width:auto; height:auto; min-height:0; margin:0; padding:0; overflow:visible; grid-column:1 / 2; }} \
         #grid .empty {{ min-height:0; height:10px; background-color:rgb(11,17,23); }} \
         #grid .payload {{ display:block; width:auto; height:auto; margin:0; padding:0; overflow:visible; font-family:monospace; font-size:10px; font-style:normal; font-weight:400; line-height:10px; letter-spacing:0; word-spacing:0; white-space:normal; word-break:normal; direction:ltr; }} \
         #grid .variant {{ display:none; }}",
        track_list
    );
    for variant in 0..4 {
        for id in ["A", "B", "C", "D", "E"] {
            style.push_str(&format!(
                " #grid .item[data-variant=\"{variant}\"][data-item=\"{id}\"] {{ background-color:{}; }} \
                  #grid .item[data-variant=\"{variant}\"][data-item=\"{id}\"] .payload[data-payload=\"{id}\"] {{ background-color:{}; }}",
                css_color(variant_color(variant, id, false)),
                css_color(variant_color(variant, id, true))
            ));
        }
    }
    for mask in 0..32 {
        let height = MIXED_MINIMUM_HEIGHT_BASE + mask;
        style.push_str(&format!(" @media (min-height:{height}px) {{"));
        for variant in 0..4 {
            let ids: &[&str] = if variant < 2 {
                &["A", "B", "C", "D", "E"]
            } else {
                &["A", "B", "C", "D"]
            };
            let variant_mask = if variant < 2 { mask } else { mask & 0b1111 };
            for id in ids {
                style.push_str(&format!(
                    " #grid .item[data-variant=\"{variant}\"][data-item=\"{id}\"] {{ min-height:0; }}"
                ));
            }
            for (bit, id) in ids.iter().enumerate() {
                if variant_mask & (1 << bit) != 0 {
                    style.push_str(&format!(
                        " #grid .item[data-variant=\"{variant}\"][data-item=\"{id}\"] {{ min-height:auto; }}"
                    ));
                }
            }
        }
        style.push_str(" }");
    }
    for layout_profile in 0..8 {
        let width = MIXED_LAYOUT_WIDTH_BASE + layout_profile;
        let variant = layout_profile / 2;
        let alignment = if layout_profile % 2 == 0 {
            "start"
        } else {
            "stretch"
        };
        style.push_str(&format!(" @media (min-width:{width}px) {{"));
        style.push_str(&format!(" #grid {{ align-content:{alignment}; }}"));
        for reset_variant in 0..4 {
            let display = if reset_variant == variant {
                "block"
            } else {
                "none"
            };
            style.push_str(&format!(
                " #grid .variant[data-variant=\"{reset_variant}\"] {{ display:{display}; }}"
            ));
        }
        style.push_str(" }");
    }

    let mut children = String::from(
        "<div id=\"grid\"><div class=\"item empty\" data-item=\"empty\" style=\"grid-row:1 / 2\"></div>",
    );
    for variant in 0..4 {
        for (id, start, span) in variant_items(variant) {
            children.push_str(&format!(
                "<div class=\"item variant\" data-variant=\"{variant}\" data-item=\"{id}\" style=\"grid-row:{start} / span {span}\"><div class=\"payload\" data-payload=\"{id}\">{}</div></div>",
                payload_text(id)
            ));
        }
    }
    children.push_str("</div>");
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><style>{style}</style></head><body>{children}</body></html>"
    )
}

fn mixed_minimum_mask(scene: &Value, variant: usize) -> usize {
    let ids: &[&str] = if variant < 2 {
        &["A", "B", "C", "D", "E"]
    } else {
        &["A", "B", "C", "D"]
    };
    let auto_items = scene["autoItems"]
        .as_array()
        .expect("mixed minimum scene records auto item IDs");
    let mut mask = 0;
    for (bit, id) in ids.iter().enumerate() {
        if auto_items.iter().any(|item| item.as_str() == Some(id)) {
            mask |= 1 << bit;
        }
    }
    assert_eq!(
        scene["minimumMask"].as_u64(),
        Some(mask as u64),
        "semantic item IDs match the documented minimum mask"
    );
    assert!(
        auto_items
            .iter()
            .all(|item| { item.as_str().is_some_and(|id| ids.contains(&id)) }),
        "mask contains only topology item IDs"
    );
    mask
}

pub fn configure_six_fit_mixed_minimum_scene(
    session: &super::super::super::RuntimeSession,
    record: &Value,
) -> spinon_core::EnvironmentRevision {
    use spinon_style::CssMediaEnvironment;

    let scene = &record["scene"];
    let variant = topology_index(scene["topology"].as_str().unwrap());
    let alignment = match scene["alignContent"].as_str().unwrap() {
        "start" => 0,
        "stretch" => 1,
        other => panic!("unsupported alignment {other:?}"),
    };
    let mask = mixed_minimum_mask(scene, variant);
    let width = MIXED_LAYOUT_WIDTH_BASE + variant * 2 + alignment;
    let height = MIXED_MINIMUM_HEIGHT_BASE + mask;
    session
        .set_root_html_environment(
            width as f32,
            height as f32,
            1.0,
            CssMediaEnvironment::MOBILE,
        )
        .expect("dynamic mixed-minimum matrix environment selects a bounded scene")
        .environment_revision
}

pub fn configure_scene(session: &super::super::super::RuntimeSession, record: &Value) {
    use spinon_style::{CssColorScheme, CssMediaEnvironment};

    let scene = &record["scene"];
    let align_index = match scene["alignContent"].as_str().unwrap() {
        "start" => 0,
        "stretch" => 1,
        other => panic!("unsupported alignment {other:?}"),
    };
    let viewport_height = TOPOLOGY_HEIGHT_BASE
        + topology_index(scene["topology"].as_str().unwrap()) * 2
        + align_index;
    let mut media = CssMediaEnvironment::MOBILE;
    media.color_scheme = if scene["minimum"] == "auto" {
        CssColorScheme::Dark
    } else {
        CssColorScheme::Light
    };
    session
        .set_root_html_environment(1280.0, viewport_height as f32, 1.0, media)
        .expect("dynamic matrix environment should select one supported scene");
}

fn frame_for_layout(
    completed: &crate::session::RuntimeLayoutCompleted,
    node_id: u64,
    label: &str,
) -> [f32; 4] {
    let frame = completed
        .frames
        .iter()
        .find(|frame| frame.node_id == node_id)
        .unwrap_or_else(|| panic!("{label}: zero-area item {node_id} has a layout frame"));
    [frame.x, frame.y, frame.width, frame.height]
}

fn assert_runtime_text_line_rects(
    runtime_text: &spinon_render::RuntimeRenderText,
    expected_payload_frame: [f32; 4],
    expected_line_rects: &[Value],
    label: &str,
) {
    const LINE_RECT_TOLERANCE: f32 = 0.5;
    assert!(
        (runtime_text.origin_x_css_px() - expected_payload_frame[0]).abs() <= 0.01
            && (runtime_text.origin_y_css_px() - expected_payload_frame[1]).abs() <= 0.01,
        "{label}: runtime text origin matches the payload frame"
    );
    let scale = runtime_text.device_scale_factor();
    let mut glyphs_by_baseline = BTreeMap::<i32, Vec<i32>>::new();
    for glyph in runtime_text.glyphs() {
        glyphs_by_baseline
            .entry(glyph.baseline_y_px())
            .or_default()
            .push(glyph.origin_x_px());
    }
    assert_eq!(
        glyphs_by_baseline.len(),
        expected_line_rects.len(),
        "{label}: runtime glyph baselines match Chrome line count"
    );

    let runtime_lines = glyphs_by_baseline.into_iter().collect::<Vec<_>>();
    let expected_lines = expected_line_rects.iter().map(frame).collect::<Vec<_>>();
    for (line_index, ((baseline, mut origins), expected)) in
        runtime_lines.into_iter().zip(expected_lines).enumerate()
    {
        origins.sort_unstable();
        assert!(!origins.is_empty(), "{label}: line has visible glyphs");
        let actual_y_delta = (baseline - runtime_lines_first_baseline(runtime_text)) as f32 / scale;
        let expected_y_delta = expected[1] - expected_lines_first_y(expected_line_rects);
        assert!(
            (actual_y_delta - expected_y_delta).abs() <= 0.01,
            "{label}: line {line_index} vertical position differs: runtime delta={actual_y_delta:?}, Chrome delta={expected_y_delta:?}"
        );

        let actual_x = runtime_text.origin_x_css_px() + origins[0] as f32 / scale;
        assert!(
            (actual_x - expected[0]).abs() <= LINE_RECT_TOLERANCE,
            "{label}: line {line_index} horizontal position differs: runtime={actual_x:?}, Chrome={:?}",
            expected[0]
        );
        let mut advances = origins
            .windows(2)
            .map(|pair| (pair[1] - pair[0]) as f32 / scale)
            .collect::<Vec<_>>();
        assert!(
            !advances.is_empty(),
            "{label}: each oracle line contains at least two letters"
        );
        advances.sort_by(f32::total_cmp);
        let median_advance = advances[advances.len() / 2];
        let estimated_width =
            (origins[origins.len() - 1] - origins[0]) as f32 / scale + median_advance;
        assert!(
            (estimated_width - expected[2]).abs() <= LINE_RECT_TOLERANCE,
            "{label}: line {line_index} advance width differs: runtime estimate={estimated_width:?}, Chrome={:?}",
            expected[2]
        );
    }
}

fn runtime_lines_first_baseline(runtime_text: &spinon_render::RuntimeRenderText) -> i32 {
    runtime_text
        .glyphs()
        .iter()
        .map(spinon_render::RuntimeGlyphBitmap::baseline_y_px)
        .min()
        .expect("rendered text contains a visible glyph")
}

fn expected_lines_first_y(expected_line_rects: &[Value]) -> f32 {
    expected_line_rects
        .first()
        .map(frame)
        .expect("Chrome text has at least one line rectangle")[1]
}

pub fn observe_current(
    session: &super::super::super::RuntimeSession,
    record: &Value,
    label: &str,
) -> SceneResult {
    let scene = &record["scene"];
    let variant = topology_index(scene["topology"].as_str().unwrap());
    let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
    let cascade_snapshot = session.ua_cascade_snapshot();
    let cascade_debug = (layout.state != crate::session::RuntimeLayoutState::Ready)
        .then_some(cascade_snapshot.completed.as_ref())
        .flatten()
        .map(|snapshot| {
            snapshot
                .roots
                .iter()
                .flat_map(|root| root.styles.elements.iter())
                .map(|style| {
                    (
                        style.node_id,
                        style.properties.get("display").cloned(),
                        style.properties.get("grid-auto-rows").cloned(),
                        style.properties.get("min-height").cloned(),
                    )
                })
                .collect::<Vec<_>>()
        });
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "{label}: layout={:?}; diagnostics={:?}; cascade={cascade:?}",
        layout.error,
        layout.diagnostics,
        cascade = cascade_debug
    );
    let completed = layout.completed.as_ref().expect("layout is published");
    let render = completed
        .render_snapshot
        .as_ref()
        .expect("render output is published");
    let track_diagnostics = completed
        .grid_track_sizing_diagnostics
        .as_ref()
        .expect("completed layout publishes Grid track diagnostics");
    let runtime_layout_revision = track_diagnostics.revision;
    let runtime_row_units = track_diagnostics
        .traces
        .iter()
        .find_map(|trace| trace.row_normalization_trace.as_ref())
        .unwrap_or_else(|| panic!("{label}: runtime row normalization trace is recorded"))
        .final_units
        .clone();
    let runtime_environment_revision = completed.key.environment_revision;
    let cascade = cascade_snapshot
        .completed
        .expect("same Root HTML revision publishes computed styles");
    assert_eq!(completed.key, cascade.key, "{label}: revision ownership");
    super::super::assert_optional_track_trace(completed, record, label);

    let styles = &cascade.roots[0].styles.elements;
    let grid = styles
        .iter()
        .find(|style| style.grid_layout.is_some())
        .expect("one parsed Grid owner exists");
    assert_eq!(
        grid.grid_layout.as_ref().unwrap().auto_rows,
        ComputedCssGridAutoRows::TrackList(computed_tracks(scene)),
        "{label}: authored track order and cap assignment"
    );
    assert_eq!(
        grid.properties.get("align-content").map(String::as_str),
        scene["alignContent"].as_str(),
        "{label}: alignment"
    );
    let rows = row_values(record);
    let mut item_frames = BTreeMap::new();
    let mut payload_frames = BTreeMap::new();
    for item in record["items"].as_array().unwrap() {
        let id = item["id"].as_str().unwrap();
        let item_color = if id == "empty" {
            color_for_item(id)
        } else {
            variant_color(variant, id, false)
        };
        let expected = frame(&item["frame"]);
        let item_style = style_for_color(styles, item_color, label);
        let actual = if expected[2] == 0.0 || expected[3] == 0.0 {
            frame_for_layout(completed, item_style.node_id.get(), label)
        } else {
            frame_for_paint(render, item_color)
        };
        assert_frame(actual, expected, &format!("{label}: item {id}"));
        assert!(item_frames.insert(id.to_owned(), actual).is_none());
        let expected_auto_minimum = if let Some(auto_items) = scene["autoItems"].as_array() {
            auto_items.iter().any(|item| item.as_str() == Some(id))
        } else {
            id != "empty" && scene["minimum"] == "auto"
        };
        let expected_minimum = if id == "empty" || !expected_auto_minimum {
            spinon_style::ComputedCssDimension::LengthPx(0.0)
        } else {
            spinon_style::ComputedCssDimension::Auto
        };
        assert_eq!(
            item_style.layout_dimensions.min_height, expected_minimum,
            "{label}: item {id} minimum"
        );
        if id == "empty" {
            continue;
        }
        let payload_frame = frame(&item["payloadFrame"]);
        let payload_color = variant_color(variant, id, true);
        let actual_payload = frame_for_paint(render, payload_color);
        assert_frame(
            actual_payload,
            payload_frame,
            &format!("{label}: payload {id}"),
        );
        assert!(
            payload_frames
                .insert(id.to_owned(), actual_payload)
                .is_none(),
            "{label}: one payload frame per text item"
        );
        let payload_style = style_for_color(styles, payload_color, label);
        let runtime_text = render
            .texts()
            .iter()
            .find(|text| text.node_id() == payload_style.node_id)
            .unwrap_or_else(|| panic!("{label}: payload {id} text is rendered"));
        assert_runtime_text_line_rects(
            runtime_text,
            payload_frame,
            item["lineRects"].as_array().unwrap(),
            &format!("{label}: text {id}"),
        );
        let span_height = item_span_height(record, item, &rows, label);
        assert!(
            (actual[3] - span_height).abs() <= 0.01,
            "{label}: item {id} frame matches its used row span"
        );
        let has_content_based_auto_minimum = if let Some(auto_items) = scene["autoItems"].as_array()
        {
            auto_items.iter().any(|item| item.as_str() == Some(id))
                && eligible_for_auto_minimum(record, id)
        } else {
            scene["minimum"] == "auto" && eligible_for_auto_minimum(record, id)
        };
        if has_content_based_auto_minimum {
            assert!(
                actual[3] + 0.01 >= actual_payload[3],
                "{label}: eligible item {id} preserves its payload floor"
            );
        }
    }
    if let Some(auto_items) = scene["autoItems"].as_array() {
        let diagnostics = completed
            .grid_track_sizing_diagnostics
            .as_ref()
            .expect("mixed-mask fixture exposes Grid contribution traces");
        let row_pass = diagnostics.traces[0]
            .passes
            .iter()
            .filter(|pass| pass.axis == spinon_layout::LayoutGridTrackSizingAxis::Rows)
            .max_by_key(|pass| pass.sequence)
            .expect("mixed-mask trace has a row sizing pass");
        for placement in scene["items"]
            .as_array()
            .expect("mixed-mask scene records row placements")
        {
            let id = placement[0].as_str().unwrap();
            let span =
                u16::try_from(placement[2].as_u64().unwrap()).expect("bounded row span fits u16");
            let item_style = style_for_color(styles, variant_color(variant, id, false), label);
            let minimum_contributions = row_pass
                .contributions
                .iter()
                .filter(|contribution| {
                    contribution.item == item_style.node_id
                        && contribution.kind
                            == spinon_layout::LayoutGridTrackSizingContributionKind::Minimum
                })
                .collect::<Vec<_>>();
            assert_eq!(
                minimum_contributions.len(),
                1,
                "{label}: item {id} contributes one minimum trace"
            );
            let contribution = minimum_contributions[0];
            assert_eq!(contribution.span, span, "{label}: item {id} span trace");
            let uses_auto_minimum = auto_items.iter().any(|item| item.as_str() == Some(id));
            let eligible = eligible_for_auto_minimum(record, id);
            let source_matches = if uses_auto_minimum && eligible {
                matches!(
                    contribution.minimum_source,
                    Some(
                        spinon_layout::LayoutGridTrackSizingMinimumContributionSource::AutomaticMinimum {
                            spans_auto_min_track: true,
                            spans_multiple_tracks: true,
                            spans_flexible_max_track: false,
                            content_based: true,
                            ..
                        }
                    )
                )
            } else if uses_auto_minimum {
                matches!(
                    contribution.minimum_source,
                    Some(
                        spinon_layout::LayoutGridTrackSizingMinimumContributionSource::AutomaticMinimum {
                            spans_auto_min_track: false,
                            spans_multiple_tracks: true,
                            spans_flexible_max_track: false,
                            content_based: false,
                            ..
                        }
                    )
                ) && contribution.value.abs() <= 0.01
            } else {
                matches!(
                    contribution.minimum_source,
                    Some(
                        spinon_layout::LayoutGridTrackSizingMinimumContributionSource::SpecifiedMinimum
                    )
                )
            };
            assert!(
                source_matches,
                "{label}: item {id} trace source {:?} matches its computed min-height mask",
                contribution.minimum_source
            );
            if uses_auto_minimum && eligible {
                let payload_height = frame(
                    &record["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|item| item["id"] == id)
                        .expect("automatic-minimum item has an oracle record")["payloadFrame"],
                )[3];
                assert!(
                    contribution.value + 0.01 >= payload_height,
                    "{label}: eligible item {id} minimum contribution preserves its payload floor"
                );
            }
        }
    }
    SceneResult {
        rows,
        runtime_row_units,
        runtime_environment_revision,
        runtime_layout_revision,
        item_frames,
        payload_frames,
    }
}

type DiagnosticTrackSnapshot = (f32, Option<f32>, bool);
type DiagnosticStageSnapshot = (String, Vec<DiagnosticTrackSnapshot>);

pub(crate) struct RowSizingDiagnostic {
    pub(crate) revision: spinon_layout::LayoutInputRevision,
    pub(crate) residual_rounding: String,
    pub(crate) target_total_units: i64,
    pub(crate) path: String,
    pub(crate) replay_units: Option<Vec<i64>>,
    pub(crate) fallback_units: Option<Vec<i64>>,
    pub(crate) residual_allocation:
        Option<spinon_layout::LayoutGridTrackSizingResidualAllocationTrace>,
    pub(crate) residual_restoration:
        Option<spinon_layout::LayoutGridTrackSizingResidualRestorationTrace>,
    pub(crate) pre_stretch_units: Vec<i64>,
    pub(crate) normalized_units: Vec<i64>,
    pub(crate) stages: Vec<DiagnosticStageSnapshot>,
    pub(crate) expected_contributions: Vec<spinon_layout::LayoutGridTrackSizingContributionTrace>,
    pub(crate) phase_replay: Vec<spinon_layout::LayoutGridTrackSizingPhaseReplayTrace>,
}

pub(crate) fn phase_replay_json(
    scene_index: usize,
    revision: spinon_layout::LayoutInputRevision,
    phases: &[spinon_layout::LayoutGridTrackSizingPhaseReplayTrace],
) -> Value {
    serde_json::json!({
        "schema":"spinon.c11-4.phase-replay/v1",
        "sceneIndex":scene_index,
        "layoutInputRevision":layout_input_revision_json(revision),
        "phases":phases
            .iter()
            .map(|phase| {
                serde_json::json!({
                    "attemptSucceeded": phase.attempt_succeeded,
                    "attemptFailure": phase.attempt_failure.as_ref().map(phase_attempt_failure_json),
                    "syncGrowthLimits": phase.sync_growth_limits,
                    "phaseSucceeded": phase.phase_succeeded,
                    "failureReason": phase.failure_reason,
                    "failureItem": phase.failure_item.map(spinon_core::NodeId::get),
                    "span": phase.span,
                    "phase": phase.phase,
                    "tracksBefore": phase.tracks_before.iter().map(|track| serde_json::json!({
                        "index": track.index,
                        "baseUnits": track.base_units,
                        "growthLimitUnits": track.growth_limit_units,
                        "infinitelyGrowable": track.infinitely_growable,
                        "intrinsicMinimum": track.intrinsic_minimum,
                        "minContentMinimum": track.min_content_minimum,
                        "maxContentMinimum": track.max_content_minimum,
                        "intrinsicMaximum": track.intrinsic_maximum,
                        "maxContentAlikeMaximum": track.max_content_alike_maximum,
                        "fitContentLimitUnits": track.fit_content_limit_units,
                    })).collect::<Vec<_>>(),
                    "contributions": phase.contributions.iter().map(|contribution| serde_json::json!({
                        "item": contribution.item.get(),
                        "valueUnits": contribution.value_units,
                        "coveredRows": contribution.covered_rows,
                        "affectedRows": contribution.affected_rows,
                        "skipReason": contribution.skip_reason,
                        "spannedUnits": contribution.spanned_units,
                        "remainingBeforeShares": contribution.remaining_before_shares,
                        "initialCandidateOrder": contribution.initial_candidate_order,
                        "initialSharePotentials": contribution.initial_share_potentials,
                        "initialShareSteps": contribution.initial_share_steps.iter().map(share_step_json).collect::<Vec<_>>(),
                        "initialShares": contribution.initial_shares,
                        "remainingAfterInitialShares": contribution.remaining_after_initial_shares,
                        "beyondCandidateOrder": contribution.beyond_candidate_order,
                        "beyondSharePotentials": contribution.beyond_share_potentials,
                        "beyondShareSteps": contribution.beyond_share_steps.iter().map(share_step_json).collect::<Vec<_>>(),
                        "beyondShares": contribution.beyond_shares,
                        "remainingAfterBeyondShares": contribution.remaining_after_beyond_shares,
                    })).collect::<Vec<_>>(),
                    "tracksAfter": phase.tracks_after.iter().map(|track| serde_json::json!({
                        "index": track.index,
                        "baseUnits": track.base_units,
                        "growthLimitUnits": track.growth_limit_units,
                        "infinitelyGrowable": track.infinitely_growable,
                        "intrinsicMinimum": track.intrinsic_minimum,
                        "minContentMinimum": track.min_content_minimum,
                        "maxContentMinimum": track.max_content_minimum,
                        "intrinsicMaximum": track.intrinsic_maximum,
                        "maxContentAlikeMaximum": track.max_content_alike_maximum,
                        "fitContentLimitUnits": track.fit_content_limit_units,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>(),
    })
}

fn layout_input_revision_json(revision: spinon_layout::LayoutInputRevision) -> Value {
    let source = match revision.source() {
        spinon_layout::LayoutSourceRevision::Tree(tree) => {
            serde_json::json!({"kind":"tree","revision":tree.get()})
        }
        spinon_layout::LayoutSourceRevision::HostDocument {
            generation,
            document,
            render_tree,
        } => serde_json::json!({
            "kind":"host-document",
            "generation":generation.get(),
            "document":document.get(),
            "renderTree":render_tree.get(),
        }),
    };
    serde_json::json!({
        "source":source,
        "style":revision.style().get(),
        "environment":revision.environment().get(),
        "intrinsicSize":revision.intrinsic_size().get(),
    })
}

pub(crate) fn residual_allocation_json(
    scene_index: usize,
    diagnostic: &RowSizingDiagnostic,
) -> Value {
    let pre_alignment_base_size_bits = diagnostic
        .stages
        .iter()
        .find(|(stage, _)| stage == "MaximizeTracks")
        .map(|(_, tracks)| {
            tracks
                .iter()
                .map(|(base_size, _, _)| base_size.to_bits())
                .collect::<Vec<_>>()
        });
    let allocation = diagnostic.residual_allocation.as_ref().map(|trace| {
        serde_json::json!({
            "rawTotalBitsHex": format!("{:016x}", trace.raw_total_bits),
            "floorTotalUnits": trace.floor_total_units,
            "targetTotalUnits": trace.target_total_units,
            "leftoverUnits": trace.leftover_units,
            "rows": trace.rows.iter().map(|row| serde_json::json!({
                "row": row.row,
                "rawSizeBits": row.raw_size_bits,
                "floorUnits": row.floor_units,
                "fractional": row.fractional,
                "baseSizeBits": row.base_size_bits,
                "growthLimitBits": row.growth_limit_bits,
                "fitContentLimitBits": row.fit_content_limit_bits,
                "growthPotentialBits": row.growth_potential_bits,
                "growthPotentialUnits": row.growth_potential_units,
                "autoTrack": row.auto_track,
                "eligible": row.eligible,
                "eligibilityReason": row.eligibility_reason,
            })).collect::<Vec<_>>(),
            "candidateOrder": trace.candidate_order,
            "selectedRows": trace.selected_rows,
            "resultingUnits": trace.resulting_units,
        })
    });
    let restoration = diagnostic.residual_restoration.as_ref().map(|trace| {
        serde_json::json!({
            "missingUnitsBefore": trace.missing_units_before,
            "steps": trace.steps.iter().map(|step| serde_json::json!({
                "row": step.row,
                "replayUnitsBefore": step.replay_units_before,
                "fallbackUnits": step.fallback_units,
                "availableUnits": step.available_units,
                "restoredUnits": step.restored_units,
                "missingUnitsAfter": step.missing_units_after,
            })).collect::<Vec<_>>(),
            "resultUnits": trace.result_units,
        })
    });
    serde_json::json!({
        "schema": "spinon.c11-4.residual-allocation/v1",
        "sceneIndex": scene_index,
        "layoutInputRevision": layout_input_revision_json(diagnostic.revision),
        "residualRounding": diagnostic.residual_rounding,
        "targetTotalUnits": diagnostic.target_total_units,
        "path": diagnostic.path,
        "replayUnits": diagnostic.replay_units,
        "fallbackUnits": diagnostic.fallback_units,
        "preStretchUnits": diagnostic.pre_stretch_units,
        "normalizedUnits": diagnostic.normalized_units,
        "preAlignmentBaseSizeBits": pre_alignment_base_size_bits,
        "residualAllocation": allocation,
        "residualRestoration": restoration,
    })
}

pub(crate) fn assert_residual_allocation_matches_diagnostic(
    diagnostic: &RowSizingDiagnostic,
    label: &str,
) {
    let trace = diagnostic
        .residual_allocation
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: fallback residual decision is recorded"));
    let fallback_units = diagnostic
        .fallback_units
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: fallback row vector is recorded"));
    assert_eq!(
        trace.rows.len(),
        fallback_units.len(),
        "{label}: every row is traced"
    );
    assert_eq!(
        trace.target_total_units, diagnostic.target_total_units,
        "{label}: residual allocator target is the normalization target"
    );
    assert_eq!(
        trace.floor_total_units + trace.leftover_units,
        trace.target_total_units,
        "{label}: floor total plus leftover equals target"
    );
    assert_eq!(
        trace.rows.iter().map(|row| row.floor_units).sum::<i64>(),
        trace.floor_total_units,
        "{label}: row floor units sum to the recorded floor total"
    );
    assert_eq!(
        fallback_units.iter().sum::<i64>(),
        trace.target_total_units,
        "{label}: fallback row vector sums to the residual target"
    );
    assert_eq!(
        trace.resulting_units, *fallback_units,
        "{label}: recorded selection reproduces fallback vector"
    );

    let mut pre_alignment_stages = diagnostic
        .stages
        .iter()
        .filter(|(stage, _)| stage == "MaximizeTracks");
    let (_, pre_alignment_tracks) = pre_alignment_stages
        .next()
        .unwrap_or_else(|| panic!("{label}: MaximizeTracks pre-alignment rows are captured"));
    assert!(
        pre_alignment_stages.next().is_none(),
        "{label}: one MaximizeTracks pre-alignment stage"
    );
    assert_eq!(
        trace.rows.len(),
        pre_alignment_tracks.len(),
        "{label}: every pre-alignment row has a residual record"
    );
    assert_eq!(
        trace
            .rows
            .iter()
            .map(|row| row.raw_size_bits)
            .collect::<Vec<_>>(),
        pre_alignment_tracks
            .iter()
            .map(|(base_size, _, _)| base_size.to_bits())
            .collect::<Vec<_>>(),
        "{label}: residual raw sizes match MaximizeTracks base-size bits"
    );
    let replay_units = diagnostic
        .replay_units
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: phase-replay units are captured"));
    assert_eq!(
        trace
            .rows
            .iter()
            .map(|row| row.floor_units)
            .collect::<Vec<_>>(),
        *replay_units,
        "{label}: pre-alignment floor vector matches phase-replay units"
    );

    let mut expected_order = trace
        .rows
        .iter()
        .filter(|row| row.eligible)
        .collect::<Vec<_>>();
    expected_order.sort_by(|left, right| {
        let potential_order = match (left.growth_potential_units, right.growth_potential_units) {
            (Some(left), Some(right)) => left.cmp(&right),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        };
        potential_order
            .then_with(|| {
                if diagnostic.residual_rounding == "UpLaterTrack" {
                    std::cmp::Ordering::Equal
                } else {
                    left.auto_track.cmp(&right.auto_track)
                }
            })
            .then_with(|| left.row.cmp(&right.row))
    });
    let expected_order = expected_order
        .into_iter()
        .map(|row| row.row)
        .collect::<Vec<_>>();
    assert_eq!(
        trace.candidate_order, expected_order,
        "{label}: candidate order follows recorded potential and tie-break keys"
    );
    assert!(
        trace.leftover_units >= 0,
        "{label}: leftover count is nonnegative"
    );
    let expected_selected = trace
        .candidate_order
        .iter()
        .rev()
        .take(usize::try_from(trace.leftover_units).expect("leftover count is nonnegative"))
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(
        trace.selected_rows, expected_selected,
        "{label}: selection is the reverse tail of the candidate order"
    );
    assert_eq!(
        trace.selected_rows.len() as i64,
        trace.leftover_units,
        "{label}: each leftover unit selects one row"
    );
    let selected = trace
        .selected_rows
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    for (expected_row, row) in trace.rows.iter().enumerate() {
        assert_eq!(
            row.row, expected_row,
            "{label}: traced rows are unique and ordered"
        );
        assert_eq!(
            fallback_units[expected_row],
            row.floor_units + if selected.contains(&row.row) { 1 } else { 0 },
            "{label}: row {} matches its floor and selection decision",
            row.row
        );
    }

    if let Some(restoration) = &diagnostic.residual_restoration {
        let replay_units = diagnostic
            .replay_units
            .as_ref()
            .unwrap_or_else(|| panic!("{label}: replay row vector is recorded"));
        assert_eq!(
            restoration.missing_units_before,
            diagnostic.target_total_units - replay_units.iter().sum::<i64>(),
            "{label}: restoration begins with the replay total deficit"
        );
        assert_eq!(
            restoration.result_units, diagnostic.pre_stretch_units,
            "{label}: restored rows are the pre-stretch normalization rows"
        );
        let mut missing = restoration.missing_units_before;
        let mut restored_result = replay_units.clone();
        let mut previous_row = usize::MAX;
        for step in &restoration.steps {
            assert!(
                step.row < restored_result.len(),
                "{label}: restoration row is in range"
            );
            assert!(
                step.row < previous_row,
                "{label}: restoration visits each selected row in reverse order"
            );
            previous_row = step.row;
            assert_eq!(restored_result[step.row], step.replay_units_before);
            assert_eq!(
                step.available_units,
                (step.fallback_units - step.replay_units_before).max(0)
            );
            assert_eq!(step.restored_units, step.available_units.min(missing));
            restored_result[step.row] += step.restored_units;
            missing -= step.restored_units;
            assert_eq!(step.missing_units_after, missing);
        }
        assert_eq!(
            missing, 0,
            "{label}: restoration accounts for the full deficit"
        );
        assert_eq!(
            restored_result, restoration.result_units,
            "{label}: replay and restoration steps produce the recorded vector"
        );
    }
}

fn phase_attempt_failure_json(
    failure: &spinon_layout::LayoutGridTrackSizingAttemptFailureTrace,
) -> Value {
    serde_json::json!({
        "boundary": failure.boundary,
        "span": failure.span,
        "reason": failure.reason,
        "replayTrackBaseUnits": failure.replay_track_base_units,
        "taffyTrackBaseUnits": failure.taffy_track_base_units,
    })
}

fn share_step_json(step: &spinon_layout::LayoutGridTrackSizingShareStepTrace) -> Value {
    serde_json::json!({
        "orderPosition": step.order_position,
        "trackIndex": step.track_index,
        "potentialUnits": step.potential_units,
        "eligible": step.eligible,
        "eligibleCountBefore": step.eligible_count_before,
        "shareRatioSumBefore": step.share_ratio_sum_before,
        "remainingBeforeUnits": step.remaining_before_units,
        "shareUnits": step.share_units,
        "remainingAfterUnits": step.remaining_after_units,
        "disposition": step.disposition,
    })
}

pub(crate) fn assert_phase_replay_complete(diagnostic: &RowSizingDiagnostic, label: &str) {
    let phases = &diagnostic.phase_replay;
    let expected = [
        (1, "minimum"),
        (1, "content-based-minimum"),
        (1, "max-content-minimum"),
        (1, "intrinsic-maximum"),
        (1, "max-content-maximum"),
        (2, "minimum"),
        (2, "content-based-minimum"),
        (2, "max-content-minimum"),
        (2, "intrinsic-maximum"),
        (2, "max-content-maximum"),
        (3, "minimum"),
        (3, "content-based-minimum"),
        (3, "max-content-minimum"),
        (3, "intrinsic-maximum"),
        (3, "max-content-maximum"),
    ];
    assert_eq!(
        phases.len(),
        expected.len() * 2,
        "{label}: two complete replay attempts"
    );
    for sync_growth_limits in [false, true] {
        let attempt = phases
            .iter()
            .filter(|phase| phase.sync_growth_limits == sync_growth_limits)
            .collect::<Vec<_>>();
        assert_eq!(
            attempt.len(),
            expected.len(),
            "{label}: 15 phases per attempt"
        );
        for (phase, (expected_span, expected_name)) in attempt.iter().zip(expected) {
            assert_eq!(phase.span, expected_span, "{label}: phase span order");
            assert_eq!(phase.phase, expected_name, "{label}: phase order");
            assert!(
                phase.phase_succeeded,
                "{label}: {expected_name} phase succeeded"
            );
            assert_eq!(phase.failure_reason, None, "{label}: no phase failure");
            assert_eq!(phase.failure_item, None, "{label}: no failed item");
            assert_eq!(
                phase.attempt_succeeded, sync_growth_limits,
                "{label}: captured phase is bound to the matching whole replay attempt"
            );
            let expected_kind = match expected_name {
                "minimum" => spinon_layout::LayoutGridTrackSizingContributionKind::Minimum,
                "content-based-minimum" | "intrinsic-maximum" => {
                    spinon_layout::LayoutGridTrackSizingContributionKind::MinContent
                }
                "max-content-minimum" | "max-content-maximum" => {
                    spinon_layout::LayoutGridTrackSizingContributionKind::MaxContent
                }
                _ => unreachable!("expected phase names are exhaustive"),
            };
            let mut expected_items = diagnostic
                .expected_contributions
                .iter()
                .filter(|contribution| {
                    contribution.span == expected_span && contribution.kind == expected_kind
                })
                .map(|contribution| {
                    let value_units = (contribution.value.is_finite() && contribution.value >= 0.0)
                        .then(|| (f64::from(contribution.value) * 64.0).round() as i64);
                    (contribution.item.get(), value_units)
                })
                .collect::<Vec<_>>();
            let mut captured_items = phase
                .contributions
                .iter()
                .map(|contribution| {
                    match contribution.skip_reason.as_deref() {
                        Some("no_affected_tracks") => assert!(
                            contribution.affected_rows.is_empty(),
                            "{label}: skipped contribution has no affected rows"
                        ),
                        None => assert!(
                            !contribution.affected_rows.is_empty(),
                            "{label}: distributed contribution has affected rows"
                        ),
                        Some(reason) => panic!("{label}: unexpected skip reason {reason:?}"),
                    }
                    (contribution.item.get(), contribution.value_units)
                })
                .collect::<Vec<_>>();
            expected_items.sort_unstable();
            captured_items.sort_unstable();
            assert_eq!(
                captured_items, expected_items,
                "{label}: every source contribution is represented exactly once for span {expected_span} phase {expected_name}"
            );
        }
        let failures = attempt
            .iter()
            .filter_map(|phase| phase.attempt_failure.as_ref())
            .collect::<Vec<_>>();
        if sync_growth_limits {
            assert!(
                failures.is_empty(),
                "{label}: successful attempt has no failure"
            );
        } else {
            assert_eq!(
                failures.len(),
                1,
                "{label}: failed attempt has one failure boundary"
            );
            assert!(attempt.last().unwrap().attempt_failure.is_some());
            let failure = failures[0];
            assert_eq!(
                failure.boundary, "pre-alignment-track-match",
                "{label}: failed replay stops at the pre-alignment track comparison"
            );
            assert_eq!(
                failure.reason, "final_track_base_size_mismatch",
                "{label}: failed replay is caused by the final track base-size mismatch"
            );
            assert_eq!(failure.span, None, "{label}: final comparison has no span");
            assert_eq!(
                failure.replay_track_base_units,
                [640, 1920, 1920, 2560, 960, 960, 853],
                "{label}: captured replay row vector"
            );
            assert_eq!(
                failure.taffy_track_base_units.as_deref(),
                Some([640, 1920, 1920, 2560, 853, 853, 853].as_slice()),
                "{label}: captured Taffy row vector"
            );
        }
    }
}

pub(crate) fn row_sizing_diagnostic_current(
    session: &super::super::super::RuntimeSession,
    label: &str,
) -> RowSizingDiagnostic {
    let layout = session.wait_for_layout_snapshot(Duration::from_secs(5));
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Ready,
        "{label}: row-unit diagnostic layout is ready"
    );
    let completed = layout.completed.expect("layout is published");
    let diagnostics = completed
        .grid_track_sizing_diagnostics
        .as_ref()
        .expect("fixture profile publishes Grid track diagnostics");
    let trace = diagnostics
        .traces
        .iter()
        .find(|trace| trace.row_normalization_trace.is_some())
        .unwrap_or_else(|| panic!("{label}: row normalization trace is recorded"));
    let normalization = trace
        .row_normalization_trace
        .as_ref()
        .expect("trace with row normalization data was selected");
    let normalized_units = normalization.final_units.clone();
    let row_pass = trace
        .passes
        .iter()
        .filter(|pass| pass.axis == spinon_layout::LayoutGridTrackSizingAxis::Rows)
        .max_by_key(|pass| pass.sequence)
        .unwrap_or_else(|| panic!("{label}: row sizing pass is recorded"));
    let stages = row_pass
        .stages
        .iter()
        .map(|stage| {
            (
                format!("{:?}", stage.stage),
                stage
                    .tracks
                    .iter()
                    .filter(|track| !track.is_gutter && !track.is_collapsed)
                    .map(|track| {
                        (
                            track.base_size,
                            track.growth_limit,
                            track.infinitely_growable,
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    RowSizingDiagnostic {
        revision: diagnostics.revision,
        residual_rounding: normalization.residual_rounding.clone(),
        target_total_units: normalization.target_total_units,
        path: normalization.path.clone(),
        replay_units: normalization.replay_units.clone(),
        fallback_units: normalization.fallback_units.clone(),
        residual_allocation: normalization.residual_allocation.clone(),
        residual_restoration: normalization.residual_restoration.clone(),
        pre_stretch_units: normalization.pre_stretch_units.clone(),
        normalized_units,
        stages,
        expected_contributions: row_pass.contributions.clone(),
        phase_replay: normalization.phase_replay.clone(),
    }
}

pub(crate) fn phase_replay_capture_revision(
    initial: &crate::session::RuntimeLayoutSnapshot,
) -> spinon_layout::LayoutInputRevision {
    let revision = initial
        .completed
        .as_ref()
        .and_then(|completed| completed.grid_track_sizing_diagnostics.as_ref())
        .expect("initial Root HTML layout publishes C11.4 revision diagnostics")
        .revision;
    let environment = revision
        .environment()
        .checked_next()
        .expect("target scene environment revision has capacity");
    spinon_layout::LayoutInputRevision::new(revision.source(), revision.style(), environment)
        .with_intrinsic_size_revision(revision.intrinsic_size())
}

pub(crate) fn assert_phase_replay_capture_revision(
    layout: &crate::session::RuntimeLayoutSnapshot,
    expected: spinon_layout::LayoutInputRevision,
    label: &str,
) {
    let completed = layout
        .completed
        .as_ref()
        .expect("captured phase replay layout is published");
    assert_eq!(
        completed.key.style_revision,
        expected.style(),
        "{label}: style revision"
    );
    assert_eq!(
        completed.key.environment_revision,
        expected.environment().get(),
        "{label}: environment revision"
    );
    match expected.source() {
        spinon_layout::LayoutSourceRevision::HostDocument {
            generation,
            document,
            render_tree,
        } => {
            assert_eq!(
                completed.key.generation,
                generation.get(),
                "{label}: document generation"
            );
            assert_eq!(
                completed.key.document_revision,
                document.get(),
                "{label}: document revision"
            );
            assert_eq!(
                completed.key.render_tree_revision,
                render_tree.get(),
                "{label}: render-tree revision"
            );
        }
        spinon_layout::LayoutSourceRevision::Tree(_) => {
            panic!("{label}: Root HTML trace uses a HostDocument revision")
        }
    }
    let actual = completed
        .grid_track_sizing_diagnostics
        .as_ref()
        .expect("captured layout publishes fixture diagnostics")
        .revision;
    assert_eq!(
        actual.source(),
        expected.source(),
        "{label}: layout source revision"
    );
    assert_eq!(
        actual.style(),
        expected.style(),
        "{label}: layout style revision"
    );
    assert_eq!(
        actual.environment(),
        expected.environment(),
        "{label}: layout environment revision"
    );
    assert_eq!(
        actual.intrinsic_size(),
        expected.intrinsic_size(),
        "{label}: intrinsic-size revision"
    );
}
