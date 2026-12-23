//! 일반 Grid가 엔진에 넘기기 전후에 거부하는 입력
use super::*;
use crate::{
    FlexDirection, GridAutoRepeat, GridAutoRepeatMode, GridTemplateAreasInput,
    JustifyContentPosition, LayoutEdges, LayoutJustifyContent, LayoutPosition, LayoutPositioning,
};

fn css_grid(columns: usize, item_count: usize) -> LayoutInput {
    let mut input = sparse_grid(columns, 1, item_count);
    container(&mut input).placement_mode = GridPlacementMode::Css;
    input
}

fn set_width(input: &mut LayoutInput, width: f32) {
    input.nodes[0].style.width = LayoutDimension::Fixed(width);
    input.viewport.width = width;
}

fn container(input: &mut LayoutInput) -> &mut GridContainerInput {
    input.grid_containers.get_mut(&id(1)).unwrap()
}

fn auto_fill(line_names: Vec<Vec<String>>) -> GridAutoRepeat {
    GridAutoRepeat {
        mode: GridAutoRepeatMode::AutoFill,
        start: 0,
        end: 1,
        line_names,
    }
}

fn error(input: &LayoutInput) -> LayoutError {
    TaffyLayoutEngine.compute(input).unwrap_err()
}

#[test]
fn css_grid_rejects_out_of_flow_children() {
    for position in [LayoutPosition::Absolute, LayoutPosition::Fixed] {
        let mut input = css_grid(2, 2);
        let positioning = LayoutPositioning {
            position,
            inset: LayoutEdges {
                top: LayoutLengthPercentage::LengthPx(0.0),
                left: LayoutLengthPercentage::LengthPx(0.0),
                ..LayoutEdges::auto()
            },
        };
        input.positioning.insert(id(3), positioning);
        assert_eq!(
            error(&input),
            LayoutError::UnsupportedGridPositionedItem(id(3))
        );
    }
}

#[test]
fn css_grid_justification_ignores_flex_direction() {
    for flex_direction in [FlexDirection::Row, FlexDirection::Column] {
        let mut input = css_grid(1, 1);
        set_width(&mut input, 100.0);
        input.nodes[0].style.flex_direction = flex_direction;
        input.nodes[0].style.justify_content = LayoutJustifyContent::Position {
            position: JustifyContentPosition::Right,
            safety: None,
        };
        assert_eq!(frame(&input, 2).x, 60.0, "{flex_direction:?}");
    }
}

#[test]
fn css_grid_counts_tracks_that_push_items_across() {
    // 같은 행에 놓은 항목은 열을 하나씩 늘린다.
    let in_first_row = |count: usize| {
        let mut input = css_grid(1, count);
        for index in 0..count {
            let item = placement(
                GridPlacementInput::Line(1),
                GridPlacementInput::Auto,
                GridPlacementInput::Auto,
                GridPlacementInput::Auto,
            );
            input.grid_items.insert(id(index as u64 + 2), item);
        }
        input
    };
    assert_eq!(frame(&in_first_row(3), 4).x, 58.0);
    assert!(matches!(
        error(&in_first_row(10_001)),
        LayoutError::GridTrackLimitExceeded {
            property: "grid-auto-columns",
            ..
        }
    ));
}

#[test]
fn css_grid_counts_columns_from_template_areas() {
    let mut input = css_grid(0, 101);
    set_width(&mut input, 480.0);
    container(&mut input).template_areas = Some(GridTemplateAreasInput {
        rows: 1,
        columns: 12,
        areas: Vec::new(),
    });
    for index in 0..101 {
        let item = GridItemInput {
            row_start: GridPlacementInput::Span(100),
            ..GridItemInput::default()
        };
        input.grid_items.insert(id(index + 2), item);
    }
    // 12열이면 900행으로 충분하다.
    TaffyLayoutEngine.compute(&input).unwrap();
}

#[test]
fn css_grid_checks_automatic_repetitions_after_layout() {
    let tall_items = |width: f32| {
        let mut input = css_grid(1, 101);
        set_width(&mut input, width);
        container(&mut input).columns_auto_repeat = Some(auto_fill(Vec::new()));
        for index in 0..101 {
            let item = GridItemInput {
                row_start: GridPlacementInput::Span(100),
                ..GridItemInput::default()
            };
            input.grid_items.insert(id(index + 2), item);
        }
        input
    };
    // 40px 열이 12개면 900행이지만 하나면 10,100행이 필요하다.
    TaffyLayoutEngine.compute(&tall_items(480.0)).unwrap();
    assert!(matches!(
        error(&tall_items(40.0)),
        LayoutError::GridTrackLimitExceeded {
            property: "grid-template-rows",
            maximum: 10_000,
            ..
        }
    ));
}

#[test]
fn css_grid_limits_names_repeated_automatically() {
    let mut input = css_grid(1, 1);
    let names = |count: usize| (0..count).map(|index| format!("line-{index}")).collect();
    container(&mut input).columns_auto_repeat = Some(auto_fill(vec![names(1_000), Vec::new()]));
    assert!(matches!(
        error(&input),
        LayoutError::InvalidGridTrackList {
            property: "grid-template-columns",
            ..
        }
    ));
    container(&mut input).columns_auto_repeat = Some(auto_fill(vec![names(10), Vec::new()]));
    TaffyLayoutEngine.compute(&input).unwrap();
}
