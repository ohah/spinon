use super::*;

pub(super) fn supports_one_fit_item_minimums(input: &LayoutInput, items: &[NodeId]) -> bool {
    if !matches!(items.len(), 3..=6) {
        return false;
    }
    let Some(control_id) = items.first() else {
        return false;
    };
    let Some(control) = input.nodes().iter().find(|node| node.id == *control_id) else {
        return false;
    };
    let Some(span_items) = items
        .iter()
        .copied()
        .skip(1)
        .map(|item_id| input.nodes().iter().find(|node| node.id == item_id))
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    let span_items_use_supported_minimums = span_items.iter().all(|item| {
        matches!(
            item.style.min_height,
            LayoutDimension::Fixed(0.0) | LayoutDimension::Auto
        )
    });
    control.style.min_height == LayoutDimension::Fixed(0.0) && span_items_use_supported_minimums
}

pub(super) fn supports_legacy_zero_control_auto_minimums(
    input: &LayoutInput,
    items: &[NodeId],
) -> bool {
    if !matches!(items.len(), 3..=6) {
        return false;
    }
    let Some(control_id) = items.first() else {
        return false;
    };
    let Some(control) = input.nodes().iter().find(|node| node.id == *control_id) else {
        return false;
    };
    control.style.min_height == LayoutDimension::Auto
        && items.iter().copied().skip(1).all(|item_id| {
            input
                .nodes()
                .iter()
                .find(|node| node.id == item_id)
                .is_some_and(|item| item.style.min_height == LayoutDimension::Fixed(0.0))
        })
}

pub(super) fn supports_one_fit_item_minimum_profile(
    input: &LayoutInput,
    items: &[NodeId],
    positive_implicit_rows: usize,
    fit_positions: &[usize],
) -> bool {
    supports_one_fit_item_minimums(input, items)
        || (positive_implicit_rows == 3
            && matches!(fit_positions, [2] | [3])
            && supports_legacy_zero_control_auto_minimums(input, items))
}

#[cfg(test)]
mod tests {
    use super::{
        supports_legacy_zero_control_auto_minimums, supports_one_fit_item_minimum_profile,
        supports_one_fit_item_minimums,
    };
    use crate::{
        LayoutDimension, LayoutInput, LayoutNode, LayoutStyle, RootSizingPolicy, Viewport,
    };
    use spinon_core::NodeId;
    use std::collections::BTreeMap;

    fn id(value: u64) -> NodeId {
        NodeId::new(value).unwrap()
    }

    fn input(control_minimum: LayoutDimension, span_minimums: &[LayoutDimension]) -> LayoutInput {
        let grid = id(1);
        let children = (2..3 + span_minimums.len() as u64)
            .map(id)
            .collect::<Vec<_>>();
        let mut nodes = vec![LayoutNode {
            id: grid,
            children: children.clone(),
            style: LayoutStyle::default(),
        }];
        for (index, child) in children.iter().copied().enumerate() {
            let min_height = if index == 0 {
                control_minimum
            } else {
                span_minimums[index - 1]
            };
            nodes.push(LayoutNode {
                id: child,
                children: Vec::new(),
                style: LayoutStyle {
                    min_height,
                    ..LayoutStyle::default()
                },
            });
        }
        LayoutInput {
            root: grid,
            revision: Default::default(),
            viewport: Viewport {
                width: 40.0,
                height: 220.0,
            },
            root_sizing: RootSizingPolicy::Match,
            nodes,
            css_math: Vec::new(),
            positioning: BTreeMap::new(),
            grid_containers: BTreeMap::new(),
            grid_items: BTreeMap::new(),
            text_paragraphs: BTreeMap::new(),
        }
    }

    fn children(input: &LayoutInput) -> Vec<NodeId> {
        input.nodes()[0].children.clone()
    }

    #[test]
    fn one_fit_item_minimums_accept_only_the_two_bounded_control_profiles() {
        let zero = LayoutDimension::Fixed(0.0);
        let auto = LayoutDimension::Auto;
        for span_minimums in [&[zero, zero][..], &[zero, auto][..], &[auto, auto][..]] {
            let input = input(zero, span_minimums);
            assert!(supports_one_fit_item_minimums(&input, &children(&input)));
        }

        let legacy = input(auto, &[zero, zero]);
        assert!(!supports_one_fit_item_minimums(&legacy, &children(&legacy)));
        assert!(supports_legacy_zero_control_auto_minimums(
            &legacy,
            &children(&legacy)
        ));

        for span_minimums in [
            &[zero, auto][..],
            &[auto, auto][..],
            &[zero, LayoutDimension::Fixed(1.0)][..],
        ] {
            let input = input(auto, span_minimums);
            assert!(!supports_one_fit_item_minimums(&input, &children(&input)));
            assert!(!supports_legacy_zero_control_auto_minimums(
                &input,
                &children(&input)
            ));
        }
        let nonzero_control = input(LayoutDimension::Fixed(1.0), &[zero, zero]);
        assert!(!supports_one_fit_item_minimums(
            &nonzero_control,
            &children(&nonzero_control)
        ));
        assert!(!supports_legacy_zero_control_auto_minimums(
            &nonzero_control,
            &children(&nonzero_control)
        ));
    }

    #[test]
    fn one_fit_item_minimums_reject_missing_control_or_span_nodes() {
        let zero = LayoutDimension::Fixed(0.0);
        let input = input(LayoutDimension::Auto, &[zero, zero]);
        let mut items = children(&input);
        assert!(!supports_one_fit_item_minimums(&input, &[]));
        items.push(id(99));
        assert!(!supports_one_fit_item_minimums(&input, &items));
    }

    #[test]
    fn legacy_zero_control_auto_is_limited_to_three_row_fit_positions_two_and_three() {
        let zero = LayoutDimension::Fixed(0.0);
        let legacy = input(LayoutDimension::Auto, &[zero, zero]);
        let items = children(&legacy);
        assert!(supports_one_fit_item_minimum_profile(
            &legacy,
            &items,
            3,
            &[2]
        ));
        assert!(supports_one_fit_item_minimum_profile(
            &legacy,
            &items,
            3,
            &[3]
        ));
        assert!(!supports_one_fit_item_minimum_profile(
            &legacy,
            &items,
            3,
            &[1]
        ));
        for fit_position in [4, 5, 6] {
            assert!(!supports_one_fit_item_minimum_profile(
                &legacy,
                &items,
                6,
                &[fit_position]
            ));
        }
    }
}
