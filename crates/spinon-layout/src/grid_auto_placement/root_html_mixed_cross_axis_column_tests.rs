use super::*;

fn column_grid(columns: usize, rows: usize, item_count: usize) -> LayoutInput {
    let mut input = mixed_cross_axis_grid(columns, rows, item_count);
    input.nodes[0].style.width = LayoutDimension::Fixed(columns as f32 * 40.0);
    input.nodes[0].style.height = LayoutDimension::Fixed(rows as f32 * 30.0);
    input.viewport = Viewport {
        width: columns as f32 * 40.0,
        height: rows as f32 * 30.0,
    };
    for item in input.nodes.iter_mut().skip(1) {
        item.style.width = LayoutDimension::Fixed(40.0);
        item.style.height = LayoutDimension::Fixed(30.0);
    }
    let container = input.grid_containers.get_mut(&id(1)).unwrap();
    container.columns = vec![GridTrackSize::LengthPx(40.0); columns];
    container.rows = vec![GridTrackSize::LengthPx(30.0); rows];
    container.auto_flow = GridAutoFlow::Column;
    container.auto_rows = GridAutoRows::Auto;
    container.auto_columns = GridAutoColumns::Auto;
    container.placement_mode = GridPlacementMode::Css;
    input
}

fn assert_frames(input: &LayoutInput, expected: &[(u64, [f32; 4])]) {
    for &(node, expected) in expected {
        let actual = frame(input, node);
        assert_eq!(
            [actual.x, actual.y, actual.width, actual.height],
            expected,
            "node {node}"
        );
    }
}

#[test]
fn column_mixed_cross_axis_places_definite_locked_and_auto_items_in_sparse_phases() {
    let mut input = column_grid(4, 3, 6);
    input.grid_items.insert(
        id(2),
        placement(
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
            GridPlacementInput::Line(1),
            GridPlacementInput::Line(2),
        ),
    );
    input.grid_items.insert(
        id(3),
        placement(
            GridPlacementInput::Line(2),
            GridPlacementInput::Line(3),
            GridPlacementInput::Line(2),
            GridPlacementInput::Line(3),
        ),
    );
    input.grid_items.insert(
        id(4),
        placement(
            GridPlacementInput::Line(1),
            GridPlacementInput::Line(2),
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
        ),
    );
    input.grid_items.insert(
        id(5),
        placement(
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
            GridPlacementInput::Line(1),
            GridPlacementInput::Line(2),
        ),
    );
    input.grid_items.insert(
        id(6),
        placement(
            GridPlacementInput::Line(1),
            GridPlacementInput::Line(2),
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
        ),
    );

    assert_frames(
        &input,
        &[
            (2, [0.0, 0.0, 40.0, 30.0]),
            (3, [40.0, 30.0, 40.0, 30.0]),
            (4, [40.0, 0.0, 40.0, 30.0]),
            (5, [0.0, 30.0, 40.0, 30.0]),
            (6, [80.0, 0.0, 40.0, 30.0]),
            (7, [80.0, 30.0, 40.0, 30.0]),
        ],
    );
}

#[test]
fn column_mixed_cross_axis_accounts_for_two_axis_spans_and_cursor_occupancy() {
    let mut input = column_grid(6, 3, 5);
    input.grid_items.insert(
        id(2),
        placement(
            GridPlacementInput::Line(1),
            GridPlacementInput::Span(2),
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
        ),
    );
    input.nodes[1].style.height = LayoutDimension::Fixed(60.0);
    input.grid_items.insert(
        id(3),
        placement(
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
            GridPlacementInput::Line(1),
            GridPlacementInput::Span(2),
        ),
    );
    input.nodes[2].style.width = LayoutDimension::Fixed(80.0);
    input.grid_items.insert(
        id(4),
        placement(
            GridPlacementInput::Line(2),
            GridPlacementInput::Line(3),
            GridPlacementInput::Line(3),
            GridPlacementInput::Line(4),
        ),
    );
    input.grid_items.insert(
        id(5),
        placement(
            GridPlacementInput::Line(2),
            GridPlacementInput::Line(3),
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
        ),
    );
    input.grid_items.insert(
        id(6),
        placement(
            GridPlacementInput::Auto,
            GridPlacementInput::Auto,
            GridPlacementInput::Line(4),
            GridPlacementInput::Line(5),
        ),
    );

    assert_frames(
        &input,
        &[
            (2, [160.0, 0.0, 40.0, 60.0]),
            (3, [0.0, 0.0, 80.0, 30.0]),
            (4, [80.0, 30.0, 40.0, 30.0]),
            (5, [200.0, 30.0, 40.0, 30.0]),
            (6, [120.0, 0.0, 40.0, 30.0]),
        ],
    );
}
