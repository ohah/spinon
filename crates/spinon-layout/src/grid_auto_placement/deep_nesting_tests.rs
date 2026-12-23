//! 허용하는 최대 깊이까지 겹친 상자를 CSS 작업 스레드와 같은 크기의 스택에서 배치한다.
use super::*;
use crate::{
    FlexDirection, FlexWrap, LayoutAlignItems, LayoutPreferredRatio, MAX_LAYOUT_TREE_DEPTH,
};

/// `spinon-runtime`의 CSS 작업 스레드가 요청하는 스택
const WORKER_STACK_BYTES: usize = 8 * 1024 * 1024;

fn lay_out_chain(name: &'static str, style: LayoutStyle) {
    let depth = MAX_LAYOUT_TREE_DEPTH as u64;
    let run = move || {
        let mut input = sparse_grid(1, 1, 0);
        let template = GridContainerInput {
            columns: vec![GridTrackSize::Auto],
            rows: Vec::new(),
            auto_rows: GridAutoRows::Auto,
            placement_mode: GridPlacementMode::Css,
            ..input.grid_containers[&id(1)].clone()
        };
        let is_grid = style.display == LayoutDisplay::Grid;
        input.root_sizing = crate::RootSizingPolicy::ResolveWithin;
        input.nodes = (1..=depth)
            .map(|index| LayoutNode {
                id: id(index),
                children: (index < depth).then(|| id(index + 1)).into_iter().collect(),
                style: if index < depth {
                    style
                } else {
                    LayoutStyle {
                        display: LayoutDisplay::Block,
                        width: LayoutDimension::Fixed(9.0),
                        height: LayoutDimension::Fixed(7.0),
                        ..LayoutStyle::default()
                    }
                },
            })
            .collect();
        input.grid_containers = (1..depth)
            .filter(|_| is_grid)
            .map(|index| (id(index), template.clone()))
            .collect();
        let leaf = frame(&input, depth);
        assert_eq!([leaf.width, leaf.height], [9.0, 7.0], "{name}");
    };
    std::thread::Builder::new()
        .name(name.into())
        .stack_size(WORKER_STACK_BYTES)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn deepest_chains_fit_in_the_worker_stack() {
    // 크기를 내용으로 정하면 단계마다 자식을 여러 번 잰다. 측정 결과를 다시 쓰지 못하면 시간이 깊이의
    // 지수로 늘어나 시험이 끝나지 않는다.
    let block = LayoutStyle {
        display: LayoutDisplay::Block,
        ..LayoutStyle::default()
    };
    let grid = LayoutStyle {
        display: LayoutDisplay::Grid,
        ..block
    };
    let column = LayoutStyle {
        display: LayoutDisplay::Flex,
        flex_direction: FlexDirection::Column,
        ..block
    };
    let ratio = Some(LayoutPreferredRatio {
        width: 2.0,
        height: 1.0,
        is_content_box: false,
    });
    for (name, style) in [
        ("block", block),
        ("grid", grid),
        (
            "baseline-grid",
            LayoutStyle {
                align_items: LayoutAlignItems::FirstBaseline,
                ..grid
            },
        ),
        (
            "wrapping-column",
            LayoutStyle {
                flex_wrap: FlexWrap::Wrap,
                ..column
            },
        ),
        (
            "ratio-block",
            LayoutStyle {
                preferred_ratio: ratio,
                ..block
            },
        ),
        (
            "ratio-column",
            LayoutStyle {
                preferred_ratio: ratio,
                ..column
            },
        ),
    ] {
        lay_out_chain(name, style);
    }
}
