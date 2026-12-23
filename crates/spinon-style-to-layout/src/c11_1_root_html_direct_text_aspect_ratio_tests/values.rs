use super::*;

fn assert_frame_with_ratio_tolerance(
    output: &crate::StyleLayoutOutput,
    node: HostNodeHandle,
    expected: [f32; 4],
    label: &str,
) {
    let frame = output.layout.frames[&node.id()];
    let actual = [frame.x, frame.y, frame.width, frame.height];
    for (index, (actual, expected)) in actual.into_iter().zip(expected).enumerate() {
        assert!(
            (actual - expected).abs() <= 0.01,
            "{label} component {index}: expected {expected}, got {actual}"
        );
    }
}

#[test]
fn parsed_root_html_direct_text_grid_accepts_finite_positive_ratio_values() {
    let grid = grid_style("");
    let short = item_style("width:auto;height:auto;", "");
    let cases = [
        (
            "width:60px;height:auto;",
            "aspect-ratio:1 / 2;",
            120.0,
            60.0,
            120.0,
        ),
        (
            "width:60px;height:auto;",
            "aspect-ratio:4 / 3;",
            45.0,
            60.0,
            45.0,
        ),
        (
            "width:60px;height:auto;",
            "aspect-ratio:1.5;",
            40.0,
            60.0,
            40.0,
        ),
        (
            "width:60px;height:auto;",
            "aspect-ratio:5 / 2;",
            24.0,
            60.0,
            24.0,
        ),
        (
            "width:60px;height:auto;",
            "aspect-ratio:3 / 2;",
            40.0,
            60.0,
            40.0,
        ),
        (
            "width:60px;height:auto;",
            "aspect-ratio:10 / 1;",
            10.0,
            60.0,
            10.0,
        ),
        ("width:60px;height:auto;", "", 10.0, 60.0, 10.0),
        (
            "width:auto;height:80px;",
            "aspect-ratio:1 / 2;",
            80.0,
            40.0,
            80.0,
        ),
        (
            "width:auto;height:30px;",
            "aspect-ratio:4 / 3;",
            30.0,
            40.0,
            30.0,
        ),
        (
            "width:auto;height:30px;",
            "aspect-ratio:3 / 2;",
            30.0,
            45.0,
            30.0,
        ),
        (
            "width:auto;height:30px;",
            "aspect-ratio:5 / 2;",
            30.0,
            75.0,
            30.0,
        ),
        (
            "width:60px;height:auto;",
            "aspect-ratio:2 / 1;",
            30.0,
            60.0,
            30.0,
        ),
        (
            "width:auto;height:30px;",
            "aspect-ratio:2 / 1;",
            30.0,
            60.0,
            30.0,
        ),
        ("width:auto;height:30px;", "", 30.0, 40.0, 30.0),
    ];
    let target_styles = cases
        .iter()
        .map(|(dimensions, ratio, _, _, _)| item_style(dimensions, ratio))
        .collect::<Vec<_>>();
    let specs = target_styles
        .iter()
        .map(|target| scene(&grid, &short, target))
        .collect::<Vec<_>>();
    let fixture = Fixture::new(&root_style(""), &specs);
    let output = fixture
        .compute()
        .expect("all finite representable ratio scenes should project");

    let mut y = 0.0;
    for (index, (scene, (_, _, row_height, target_width, target_height))) in
        fixture.scenes.iter().zip(cases).enumerate()
    {
        assert_frame_with_ratio_tolerance(
            &output,
            scene.grid,
            [0.0, y, 70.0, row_height],
            &format!("scene {index} Grid"),
        );
        assert_frame_with_ratio_tolerance(
            &output,
            scene.items[0],
            [0.0, y, 10.0, 10.0],
            &format!("scene {index} short item"),
        );
        assert_frame_with_ratio_tolerance(
            &output,
            scene.items[1],
            [10.0, y, target_width, target_height],
            &format!("scene {index} ratio target"),
        );
        y += row_height;
    }
}

#[test]
fn parsed_root_html_direct_text_grid_applies_bounded_px_min_max_to_target_item() {
    let grid = grid_style("");
    let short = item_style("width:auto;height:auto;", "");
    let cases = [
        (
            "width:60px;height:auto;",
            "aspect-ratio:2 / 1;",
            30.0,
            60.0,
            30.0,
            "auto",
            "none",
            "auto",
            "none",
        ),
        (
            "width:60px;height:auto;min-height:40px;",
            "aspect-ratio:2 / 1;",
            40.0,
            60.0,
            40.0,
            "auto",
            "none",
            "40px",
            "none",
        ),
        (
            "width:60px;height:auto;max-height:20px;",
            "aspect-ratio:2 / 1;",
            20.0,
            60.0,
            20.0,
            "auto",
            "none",
            "auto",
            "20px",
        ),
        (
            "width:60px;height:auto;min-height:40px;max-height:20px;",
            "aspect-ratio:2 / 1;",
            40.0,
            60.0,
            40.0,
            "auto",
            "none",
            "40px",
            "20px",
        ),
        (
            "width:60px;height:auto;min-height:40px;",
            "",
            40.0,
            60.0,
            40.0,
            "auto",
            "none",
            "40px",
            "none",
        ),
        (
            "width:auto;height:30px;",
            "aspect-ratio:2 / 1;",
            30.0,
            60.0,
            30.0,
            "auto",
            "none",
            "auto",
            "none",
        ),
        (
            "width:auto;height:30px;min-width:70px;",
            "aspect-ratio:2 / 1;",
            30.0,
            70.0,
            30.0,
            "70px",
            "none",
            "auto",
            "none",
        ),
        (
            "width:auto;height:30px;max-width:50px;",
            "aspect-ratio:2 / 1;",
            30.0,
            50.0,
            30.0,
            "auto",
            "50px",
            "auto",
            "none",
        ),
        (
            "width:auto;height:30px;min-width:70px;max-width:50px;",
            "aspect-ratio:2 / 1;",
            30.0,
            70.0,
            30.0,
            "70px",
            "50px",
            "auto",
            "none",
        ),
        (
            "width:auto;height:30px;max-width:50px;",
            "",
            30.0,
            40.0,
            30.0,
            "auto",
            "50px",
            "auto",
            "none",
        ),
    ];
    let target_styles = cases
        .iter()
        .map(|(dimensions, ratio, ..)| item_style(dimensions, ratio))
        .collect::<Vec<_>>();
    let specs = target_styles
        .iter()
        .map(|target| scene(&grid, &short, target))
        .collect::<Vec<_>>();
    let fixture = Fixture::new(&root_style(""), &specs);
    let output = fixture
        .compute()
        .expect("the bounded direct-pixel min/max scenes should project");
    let expected_minimum = |value: &str| match value {
        "auto" => spinon_style::ComputedCssDimension::Auto,
        value => spinon_style::ComputedCssDimension::LengthPx(
            value
                .strip_suffix("px")
                .expect("expected CSS minimum should use px or auto")
                .parse()
                .unwrap(),
        ),
    };
    let expected_maximum = |value: &str| match value {
        "none" => spinon_style::ComputedCssMaxSize::None,
        value => spinon_style::ComputedCssMaxSize::LengthPx(
            value
                .strip_suffix("px")
                .expect("expected CSS maximum should use px or none")
                .parse()
                .unwrap(),
        ),
    };

    let mut y = 0.0;
    for (index, (scene, case)) in fixture.scenes.iter().zip(cases).enumerate() {
        let (
            _,
            _,
            row_height,
            target_width,
            target_height,
            min_width,
            max_width,
            min_height,
            max_height,
        ) = case;
        assert_frame_with_ratio_tolerance(
            &output,
            scene.grid,
            [0.0, y, 70.0, row_height],
            &format!("scene {index} Grid auto row"),
        );
        assert_frame_with_ratio_tolerance(
            &output,
            scene.items[0],
            [0.0, y, 10.0, 10.0],
            &format!("scene {index} short item"),
        );
        assert_frame_with_ratio_tolerance(
            &output,
            scene.items[1],
            [10.0, y, target_width, target_height],
            &format!("scene {index} target"),
        );
        let grid_style = output
            .computed_styles
            .elements
            .iter()
            .find(|element| element.node_id == scene.grid.id())
            .expect("Grid computed style should be present");
        assert_eq!(
            grid_style.grid_layout.as_ref().unwrap().columns,
            [
                spinon_style::ComputedCssGridTrackSize::LengthPx(10.0),
                spinon_style::ComputedCssGridTrackSize::LengthPx(60.0),
            ],
            "scene {index} Grid columns"
        );
        assert_eq!(
            grid_style.grid_layout.as_ref().unwrap().rows,
            [spinon_style::ComputedCssGridTrackSize::Auto],
            "scene {index} Grid rows"
        );
        let target_style = output
            .computed_styles
            .elements
            .iter()
            .find(|element| element.node_id == scene.items[1].id())
            .expect("target computed style should be present");
        for (property, expected) in [
            ("min-width", min_width),
            ("max-width", max_width),
            ("min-height", min_height),
            ("max-height", max_height),
        ] {
            assert_eq!(
                target_style.properties.get(property).map(String::as_str),
                Some(expected),
                "scene {index} computed {property}"
            );
        }
        assert_eq!(
            target_style.layout_dimensions.min_width,
            expected_minimum(min_width),
            "scene {index} typed min-width"
        );
        assert_eq!(
            target_style.layout_dimensions.max_width,
            expected_maximum(max_width),
            "scene {index} typed max-width"
        );
        assert_eq!(
            target_style.layout_dimensions.min_height,
            expected_minimum(min_height),
            "scene {index} typed min-height"
        );
        assert_eq!(
            target_style.layout_dimensions.max_height,
            expected_maximum(max_height),
            "scene {index} typed max-height"
        );
        y += row_height;
    }
}

#[test]
fn ratios_indistinguishable_from_zero_are_not_used() {
    let grid = grid_style("");
    let short = item_style("width:auto;height:auto;", "");
    let tiny = item_style("width:60px;height:auto;", "aspect-ratio:2e-37 / 1;");
    let fixture = Fixture::new(&root_style(""), &[scene(&grid, &short, &tiny)]);
    let output = fixture.compute().unwrap();

    assert_frame(
        &output,
        fixture.scenes[0].items[1],
        [10.0, 0.0, 60.0, 10.0],
        "0과 구별할 수 없는 비율은 없는 것과 같다",
    );
}

#[test]
fn finite_ratio_transfers_below_text_minima_keep_the_automatic_minimum() {
    let grid = grid_style("");
    let short = item_style("width:auto;height:auto;", "");
    let height_locked = item_style("width:auto;height:30px;", "aspect-ratio:1 / 100;");
    let width_locked = item_style("width:60px;height:auto;", "aspect-ratio:100 / 1;");
    let specs = [
        scene(&grid, &short, &width_locked),
        scene(&grid, &short, &height_locked),
    ];
    let fixture = Fixture::new(&root_style(""), &specs);
    let output = fixture
        .compute()
        .expect("finite ratios with text automatic minima should remain supported");

    assert_frame(
        &output,
        fixture.scenes[0].grid,
        [0.0, 0.0, 70.0, 10.0],
        "100:1 width-locked auto row keeps the one-line text minimum",
    );
    assert_frame(
        &output,
        fixture.scenes[0].items[1],
        [10.0, 0.0, 60.0, 10.0],
        "100:1 width-locked target keeps its one-line text minimum",
    );
    assert_frame(
        &output,
        fixture.scenes[1].grid,
        [0.0, 10.0, 70.0, 30.0],
        "1:100 height-locked scene keeps fixed row height",
    );
    assert_frame(
        &output,
        fixture.scenes[1].items[1],
        [10.0, 10.0, 40.0, 30.0],
        "1:100 width transfer remains clamped by the Ahem text minimum",
    );
}
