use super::super::source;
use super::*;

pub(in crate::session::tests::root_html_grid_fit_content_auto_rows::repeated_text_span::two_fit_mixed_auto_minimum) fn topology_item_ids(
    topology: &str,
) -> &'static [&'static str] {
    if topology.starts_with("span2Six-") {
        &["A", "B", "C", "D", "E"]
    } else if topology.starts_with("span2Span3Six-") {
        &["A", "B", "C", "D"]
    } else {
        panic!("unknown two-fit mixed topology {topology:?}")
    }
}

pub(in crate::session::tests::root_html_grid_fit_content_auto_rows::repeated_text_span::two_fit_mixed_auto_minimum) fn encoded_minimum_mask(
    scene: &Value,
) -> usize {
    let topology = scene["topology"].as_str().expect("topology is a string");
    let ids = topology_item_ids(topology);
    let mask_item_ids = scene["maskItemIds"]
        .as_array()
        .expect("scene records semantic mask IDs")
        .iter()
        .map(|item| item.as_str().expect("mask item ID is a string"))
        .collect::<Vec<_>>();
    assert_eq!(
        mask_item_ids, ids,
        "mask bit order is semantic item ID order"
    );
    let auto_item_ids = scene["autoItemIds"]
        .as_array()
        .expect("scene records automatic-minimum item IDs")
        .iter()
        .map(|item| item.as_str().expect("automatic-minimum ID is a string"))
        .collect::<Vec<_>>();
    let mut mask = 0;
    for (bit, id) in ids.iter().enumerate() {
        if auto_item_ids.contains(id) {
            mask |= 1 << bit;
        }
    }
    assert_eq!(scene["minimumMask"].as_u64(), Some(mask as u64));
    assert_eq!(
        auto_item_ids,
        ids.iter()
            .enumerate()
            .filter_map(|(bit, id)| (mask & (1 << bit) != 0).then_some(*id))
            .collect::<Vec<_>>(),
        "mask ownership stays attached to semantic IDs"
    );
    mask
}

fn numeric_rect(value: &Value, label: &str) -> [f64; 4] {
    let values = value
        .as_array()
        .unwrap_or_else(|| panic!("{label}: rect is an array"));
    assert_eq!(values.len(), 4, "{label}: four rect components");
    let rect = std::array::from_fn(|index| {
        values[index]
            .as_f64()
            .unwrap_or_else(|| panic!("{label}: finite rect component"))
    });
    assert!(rect.into_iter().all(f64::is_finite), "{label}: finite rect");
    rect
}

pub(in crate::session::tests::root_html_grid_fit_content_auto_rows::repeated_text_span::two_fit_mixed_auto_minimum) fn assert_css_text_line_geometry(
    session: &super::super::super::RuntimeSession,
    record: &Value,
    label: &str,
) -> BTreeMap<String, Vec<[f32; 4]>> {
    let snapshot = session.wait_for_layout_snapshot(std::time::Duration::from_secs(5));
    assert_eq!(
        snapshot.state,
        crate::session::RuntimeLayoutState::Ready,
        "{label}: CSS text geometry is read after the requested layout revision is ready; error={:?}; diagnostics={:?}",
        snapshot.error,
        snapshot.diagnostics
    );
    let completed = snapshot
        .completed
        .as_ref()
        .expect("text geometry is measured from the published RuntimeSession layout");
    assert_eq!(
        snapshot.requested,
        Some(completed.key),
        "{label}: completed text geometry belongs to the requested layout revision"
    );
    let diagnostics = completed
        .grid_track_sizing_diagnostics
        .as_ref()
        .expect("fixture layout retains CSS text diagnostics");
    assert_eq!(
        completed.key.style_revision,
        diagnostics.revision.style(),
        "{label}: Grid diagnostics belong to the published style revision"
    );
    assert_eq!(
        completed.key.environment_revision,
        diagnostics.revision.environment().get(),
        "{label}: Grid diagnostics belong to the published environment revision"
    );
    match diagnostics.revision.source() {
        spinon_layout::LayoutSourceRevision::HostDocument {
            generation,
            document,
            render_tree,
        } => {
            assert_eq!(completed.key.generation, generation.get());
            assert_eq!(completed.key.document_revision, document.get());
            assert_eq!(completed.key.render_tree_revision, render_tree.get());
        }
        spinon_layout::LayoutSourceRevision::Tree(_) => {
            panic!("{label}: Root HTML text geometry uses a HostDocument revision")
        }
    }
    assert!(
        diagnostics
            .text_layout_snapshots
            .iter()
            .all(|text| text.revision == diagnostics.revision),
        "{label}: text layout snapshots belong to the same revision as Grid diagnostics"
    );
    let render = completed
        .render_snapshot
        .as_ref()
        .expect("text geometry revision has a render snapshot");
    let mut text_rects = BTreeMap::new();

    for item in record["items"]
        .as_array()
        .expect("oracle items are an array")
    {
        let id = item["id"].as_str().expect("semantic item ID is a string");
        if id == "empty" {
            continue;
        }
        let expected_text = source::payload_text(id);
        let layouts = diagnostics
            .text_layout_snapshots
            .iter()
            .filter(|text| text.layout.text == expected_text)
            .collect::<Vec<_>>();
        assert_eq!(
            layouts.len(),
            1,
            "{label}: one CSS text layout owns item {id}"
        );
        let text_layout = layouts[0];
        assert_eq!(
            text_layout.layout.lines.len(),
            item["lineRects"].as_array().unwrap().len()
        );
        let source_nodes = text_layout
            .layout
            .sources
            .iter()
            .map(|source| source.node)
            .collect::<BTreeSet<_>>();
        assert!(
            !source_nodes.is_empty(),
            "{label}: text {id} has source nodes"
        );
        let runtime_text = render
            .texts()
            .iter()
            .find(|text| text.node_id() == text_layout.input.node)
            .unwrap_or_else(|| panic!("{label}: text {id} has a painted runtime owner"));
        let expected_payload = numeric_rect(
            &item["payloadFrame"],
            &format!("{label}: text {id} payload frame"),
        );
        for (axis, origin) in [
            runtime_text.origin_x_css_px(),
            runtime_text.origin_y_css_px(),
        ]
        .into_iter()
        .enumerate()
        {
            assert!(
                (f64::from(origin) - expected_payload[axis]).abs() <= 0.01,
                "{label}: text {id} origin axis {axis} differs: runtime={origin:?}, Chrome={:?}",
                expected_payload[axis]
            );
        }
        let expected_line_rects = item["lineRects"].as_array().unwrap();
        let mut actual_rects = Vec::with_capacity(expected_line_rects.len());
        let first_chrome_line_y = expected_line_rects
            .first()
            .map(|line| numeric_rect(line, &format!("{label}: text {id} first line"))[1])
            .expect("text has at least one Chrome line rectangle");
        let first_runtime_line_top = text_layout.layout.lines[0].line_top;

        for (line_index, expected_value) in expected_line_rects.iter().enumerate() {
            let expected = numeric_rect(
                expected_value,
                &format!("{label}: text {id} line {line_index}"),
            );
            let fragments = text_layout
                .layout
                .inline_fragments
                .iter()
                .filter(|fragment| {
                    fragment.line_index == line_index && source_nodes.contains(&fragment.node)
                })
                .collect::<Vec<_>>();
            assert_eq!(
                fragments.len(),
                1,
                "{label}: text {id} line {line_index} has one source fragment"
            );
            let rect = fragments[0].rect;
            let actual = [
                runtime_text.origin_x_css_px() + rect.x,
                runtime_text.origin_y_css_px() + rect.y,
                rect.width,
                rect.height,
            ];
            let line = &text_layout.layout.lines[line_index];
            assert!(
                line.line_top.is_finite()
                    && line.line_height.is_finite()
                    && line.advance.is_finite()
                    && line.baseline.is_finite(),
                "{label}: text {id} line {line_index} has finite CSS line metrics"
            );
            assert!(
                (rect.height - line.line_height).abs() <= 0.01,
                "{label}: text {id} line {line_index} content rect height matches its CSS line height: rect={:?}, line_height={:?}",
                rect.height,
                line.line_height
            );
            let runtime_line_delta = line.line_top - first_runtime_line_top;
            let chrome_range_delta = expected[1] - first_chrome_line_y;
            assert!(
                (f64::from(runtime_line_delta) - chrome_range_delta).abs() <= 0.01,
                "{label}: text {id} line {line_index} vertical advance matches Chrome: RuntimeSession={runtime_line_delta:?}, Chrome Range={chrome_range_delta:?}; absolute rects are retained separately because CSS TextRect line-content bounds and Range.getClientRects font-metric bounds have different semantics"
            );
            actual_rects.push(actual);
        }
        assert!(text_rects.insert(id.to_owned(), actual_rects).is_none());
    }
    text_rects
}

pub(in crate::session::tests::root_html_grid_fit_content_auto_rows::repeated_text_span::two_fit_mixed_auto_minimum) fn validate_record(
    record: &Value,
) -> (usize, bool, bool) {
    let scene = &record["scene"];
    let label = format!("Chrome scene {}", record["index"]);
    let ids = topology_item_ids(scene["topology"].as_str().unwrap());
    encoded_minimum_mask(scene);
    let track_list = scene["trackList"].as_str().unwrap();
    let track_members = scene["trackMembers"].as_array().unwrap();
    assert_eq!(track_members.len(), 6, "{label}: six authored tracks");
    assert_eq!(
        track_members
            .iter()
            .filter(|item| item
                .as_str()
                .is_some_and(|value| value.starts_with("fit-content(")))
            .count(),
        2,
        "{label}: exactly two fit-content tracks"
    );
    assert_eq!(
        track_members
            .iter()
            .map(|item| item.as_str().unwrap())
            .collect::<Vec<_>>()
            .join(" "),
        track_list,
        "{label}: authored order is retained"
    );
    let fit_positions = scene["fitPositions"].as_array().unwrap();
    let fit_caps = scene["fitCaps"].as_array().unwrap();
    assert_eq!(fit_positions.len(), 2, "{label}: two 1-based fit positions");
    assert_eq!(fit_caps.len(), 2, "{label}: two ordered cap values");
    for index in 0..2 {
        let position = usize::try_from(fit_positions[index].as_u64().unwrap()).unwrap();
        let cap = fit_caps[index].as_str().unwrap();
        assert_eq!(
            track_members[position - 1].as_str(),
            Some(format!("fit-content({cap})").as_str()),
            "{label}: cap belongs to the recorded semantic fit position"
        );
    }
    assert!(matches!(
        scene["alignContent"].as_str(),
        Some("start" | "stretch")
    ));
    assert_eq!(record["computedAutoRows"], track_list);
    assert_eq!(record["computedAlignContent"], scene["alignContent"]);
    assert_eq!(record["computedOverflowX"], "visible");
    assert_eq!(record["computedOverflowY"], "visible");
    assert_eq!(
        numeric_rect(&record["gridFrame"], &label),
        [0.0, 0.0, 40.0, 220.0]
    );

    let rows = record["rowValues"].as_array().unwrap();
    assert_eq!(rows.len(), 7, "{label}: one explicit and six implicit rows");
    let row_sum = rows
        .iter()
        .map(|value| value.as_f64().unwrap())
        .sum::<f64>();
    assert!(
        rows.iter().all(|value| {
            value
                .as_f64()
                .is_some_and(|row| row.is_finite() && row >= 0.0)
        }),
        "{label}: used rows are finite and non-negative"
    );
    assert!(row_sum <= 220.01, "{label}: used rows fit within the Grid");

    let placements = scene["items"].as_array().unwrap();
    assert_eq!(placements.len(), ids.len(), "{label}: topology item count");
    let oracle_items = record["items"].as_array().unwrap();
    assert_eq!(
        oracle_items.len(),
        ids.len() + 1,
        "{label}: explicit control plus items"
    );
    let empty = oracle_items
        .iter()
        .find(|item| item["id"] == "empty")
        .expect("explicit control is observed");
    assert_eq!(
        empty["minHeight"], "0px",
        "{label}: explicit control remains zero"
    );
    assert_eq!(
        numeric_rect(&empty["frame"], &label),
        [0.0, 0.0, 40.0, 10.0]
    );

    let mut payload_overflows = false;
    let mut line_overflows = false;
    for id in ids {
        let item = oracle_items
            .iter()
            .find(|item| item["id"] == *id)
            .unwrap_or_else(|| panic!("{label}: missing semantic item {id}"));
        let expected_minimum = if scene["autoItemIds"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry.as_str() == Some(id))
        {
            "auto"
        } else {
            "0px"
        };
        assert_eq!(
            item["minHeight"], expected_minimum,
            "{label}: minimum for {id}"
        );
        assert_eq!(item["text"], source::payload_text(id));
        let item_frame = numeric_rect(&item["frame"], &format!("{label} item {id}"));
        assert!(item_frame[3] >= 0.0 && item_frame[1] + item_frame[3] <= 220.01);
        let payload = numeric_rect(&item["payloadFrame"], &format!("{label} payload {id}"));
        assert!(payload[3] >= 0.0);
        payload_overflows |= payload[1] + payload[3] > 220.01;
        let line_rects = item["lineRects"].as_array().unwrap();
        assert!(!line_rects.is_empty(), "{label}: text {id} has line rects");
        for line in line_rects {
            let line = numeric_rect(line, &format!("{label} line {id}"));
            assert!(
                line[2] > 0.0 && line[3] > 0.0,
                "{label}: positive text line rect"
            );
            line_overflows |= line[1] + line[3] > 220.01;
        }
    }
    (ids.len(), payload_overflows, line_overflows)
}

pub(in crate::session::tests::root_html_grid_fit_content_auto_rows::repeated_text_span::two_fit_mixed_auto_minimum) fn with_auto_items_for_existing_observer(
    record: &Value,
) -> Value {
    let mut adapted = record.clone();
    let auto_items = adapted["scene"]["autoItemIds"].clone();
    adapted["scene"]["autoItems"] = auto_items;
    adapted
}
