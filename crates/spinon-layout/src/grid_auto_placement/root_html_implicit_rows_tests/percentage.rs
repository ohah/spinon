use super::*;

fn wrap_root_html_grid_in_fixed_parent(input: &mut LayoutInput) {
    let grid = input.nodes.remove(0);
    let parent = id(100);
    input.nodes.insert(
        0,
        crate::LayoutNode {
            id: parent,
            children: vec![grid.id],
            style: crate::LayoutStyle {
                width: LayoutDimension::Fixed(100.0),
                height: LayoutDimension::Fixed(100.0),
                ..crate::LayoutStyle::default()
            },
        },
    );
    input.nodes.insert(1, grid);
    input.root = parent;
    input.viewport.width = 100.0;
    input.viewport.height = 100.0;
}

#[test]
fn root_html_percentage_implicit_row_list_cycles_from_first_implicit_row() {
    let input = root_html_implicit_row_list_grid(
        100.0,
        &[20.0, 20.0, 10.0, 10.0, 20.0, 20.0, 10.0, 10.0, 20.0, 20.0],
        vec![
            GridTrackSize::Percentage(0.1),
            GridTrackSize::Percentage(0.2),
        ],
    );
    let result = TaffyLayoutEngine.compute(&input).unwrap();
    let frames = (2..=11)
        .map(|node| {
            let frame = result.frames[&id(node)];
            [frame.x, frame.y, frame.width, frame.height]
        })
        .collect::<Vec<_>>();

    assert_eq!(
        frames,
        vec![
            [0.0, 0.0, 40.0, 20.0],
            [45.0, 0.0, 55.0, 20.0],
            [0.0, 25.0, 40.0, 10.0],
            [45.0, 25.0, 55.0, 10.0],
            [0.0, 40.0, 40.0, 20.0],
            [45.0, 40.0, 55.0, 20.0],
            [0.0, 65.0, 40.0, 10.0],
            [45.0, 65.0, 55.0, 10.0],
            [0.0, 80.0, 40.0, 20.0],
            [45.0, 80.0, 55.0, 20.0],
        ]
    );
    assert_eq!(
        result.frames[&id(1)],
        crate::LayoutFrame {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 100.0,
        }
    );
}

#[test]
fn root_html_percentage_row_gap_resolves_against_the_definite_content_height() {
    let mut input = root_html_implicit_row_list_grid(
        100.0,
        &[20.0, 20.0, 10.0],
        vec![GridTrackSize::Percentage(0.25)],
    );
    input.nodes[0].style.gap.row = LayoutLengthPercentage::percent(0.1);
    wrap_root_html_grid_in_fixed_parent(&mut input);

    let output = TaffyLayoutEngine.compute(&input).unwrap();
    let second_row = output.frames[&id(4)];
    assert_eq!(
        [
            second_row.x,
            second_row.y,
            second_row.width,
            second_row.height
        ],
        [0.0, 30.0, 40.0, 10.0]
    );
}

#[test]
fn root_html_hidden_grid_items_do_not_add_percentage_gap_extent() {
    let mut input = root_html_implicit_row_list_grid(
        1.0,
        &[20.0, 20.0, 10.0],
        vec![GridTrackSize::Percentage(0.0)],
    );
    input.nodes[0].style.gap.row = LayoutLengthPercentage::percent(f32::MAX);
    input.nodes[3].style.display = crate::LayoutDisplay::None;
    wrap_root_html_grid_in_fixed_parent(&mut input);

    let output = TaffyLayoutEngine
        .compute(&input)
        .expect("the hidden third item must not introduce an implicit-row gutter");
    assert_eq!(output.frames[&id(2)].y, 0.0);
    assert_eq!(output.frames[&id(3)].y, 0.0);
}

#[test]
fn root_html_mixed_px_percentage_implicit_rows_resolve_against_definite_height_and_overflow_visibly()
 {
    let input = root_html_implicit_row_list_grid(
        120.0,
        &[20.0, 20.0, 15.0, 15.0, 30.0, 30.0, 15.0, 15.0, 30.0, 30.0],
        vec![
            GridTrackSize::LengthPx(15.0),
            GridTrackSize::Percentage(0.25),
        ],
    );
    let result = TaffyLayoutEngine.compute(&input).unwrap();
    let frames = (2..=11)
        .map(|node| {
            let frame = result.frames[&id(node)];
            [frame.x, frame.y, frame.width, frame.height]
        })
        .collect::<Vec<_>>();

    assert_eq!(
        frames,
        vec![
            [0.0, 0.0, 40.0, 20.0],
            [45.0, 0.0, 55.0, 20.0],
            [0.0, 25.0, 40.0, 15.0],
            [45.0, 25.0, 55.0, 15.0],
            [0.0, 45.0, 40.0, 30.0],
            [45.0, 45.0, 55.0, 30.0],
            [0.0, 80.0, 40.0, 15.0],
            [45.0, 80.0, 55.0, 15.0],
            [0.0, 100.0, 40.0, 30.0],
            [45.0, 100.0, 55.0, 30.0],
        ]
    );
    assert_eq!(
        result.frames[&id(1)],
        crate::LayoutFrame {
            x: 0.0,
            y: 0.0,
            width: 100.0,
            height: 120.0,
        }
    );
    assert_eq!(
        result.frames[&id(11)].y + result.frames[&id(11)].height,
        130.0
    );
}

#[test]
fn root_html_percentage_auto_rows_compose_with_explicit_percentage_and_fraction_rows() {
    let mut input = root_html_implicit_row_list_grid(
        80.0,
        &[20.0, 20.0, 42.0, 42.0, 8.0, 8.0],
        vec![GridTrackSize::Percentage(0.1)],
    );
    input.grid_containers.get_mut(&id(1)).unwrap().rows = vec![
        GridTrackSize::Percentage(0.25),
        GridTrackSize::Fraction(1.0),
    ];
    let result = TaffyLayoutEngine.compute(&input).unwrap();
    let frames = (2..=7)
        .map(|node| {
            let frame = result.frames[&id(node)];
            [frame.x, frame.y, frame.width, frame.height]
        })
        .collect::<Vec<_>>();

    assert_eq!(
        frames,
        vec![
            [0.0, 0.0, 40.0, 20.0],
            [45.0, 0.0, 55.0, 20.0],
            [0.0, 25.0, 40.0, 42.0],
            [45.0, 25.0, 55.0, 42.0],
            [0.0, 72.0, 40.0, 8.0],
            [45.0, 72.0, 55.0, 8.0],
        ]
    );
}

#[test]
fn root_html_zero_height_percentage_implicit_row_is_zero_but_item_can_overflow() {
    let mut input = root_html_implicit_row_list_grid(
        0.0,
        &[0.0, 0.0, 7.0],
        vec![GridTrackSize::Percentage(0.5)],
    );
    input.grid_containers.get_mut(&id(1)).unwrap().rows = vec![GridTrackSize::LengthPx(0.0)];
    wrap_root_html_grid_in_fixed_parent(&mut input);
    let result = TaffyLayoutEngine.compute(&input).unwrap();

    assert_eq!(
        result.frames[&id(4)],
        crate::LayoutFrame {
            x: 0.0,
            y: 5.0,
            width: 40.0,
            height: 7.0,
        }
    );
}
