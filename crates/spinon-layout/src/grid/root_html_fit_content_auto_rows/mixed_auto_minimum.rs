use super::*;

pub(super) fn span_items_include_zero_minimum(
    input: &LayoutInput,
    index: &BTreeMap<NodeId, usize>,
    visible_children: &[NodeId],
) -> bool {
    let mut has_zero = false;
    for item_id in visible_children.iter().copied().skip(1) {
        let Some(item_index) = index.get(&item_id) else {
            return false;
        };
        match input.nodes()[*item_index].style.min_height {
            LayoutDimension::Fixed(0.0) => has_zero = true,
            LayoutDimension::Auto => {}
            _ => return false,
        }
    }
    has_zero
}

pub(super) fn supports_mixed_minimum_cap_pair(tracks: &[GridTrackSize]) -> bool {
    let mut fit_caps = tracks.iter().filter_map(|track| match track {
        GridTrackSize::FitContent(cap) => Some(*cap),
        _ => None,
    });
    let (Some(first), Some(second)) = (fit_caps.next(), fit_caps.next()) else {
        return false;
    };
    if fit_caps.next().is_some() {
        return false;
    }

    let pairs = [
        [
            GridTrackLengthPercentage::LengthPx(0.0),
            GridTrackLengthPercentage::Percentage(0.0),
        ],
        [
            GridTrackLengthPercentage::LengthPx(10.0),
            GridTrackLengthPercentage::LengthPx(20.0),
        ],
        [
            GridTrackLengthPercentage::LengthPx(10.0),
            GridTrackLengthPercentage::Percentage(0.2),
        ],
        [
            GridTrackLengthPercentage::Percentage(0.2),
            GridTrackLengthPercentage::Percentage(1.2),
        ],
    ];
    pairs
        .iter()
        .any(|pair| [first, second] == *pair || [first, second] == [pair[1], pair[0]])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track_list(
        first: GridTrackLengthPercentage,
        second: GridTrackLengthPercentage,
    ) -> Vec<GridTrackSize> {
        vec![
            GridTrackSize::FitContent(first),
            GridTrackSize::MinContent,
            GridTrackSize::FitContent(second),
            GridTrackSize::MinContent,
            GridTrackSize::MaxContent,
            GridTrackSize::Auto,
        ]
    }

    #[test]
    fn mixed_minimum_cap_pair_allows_only_the_four_precompared_pairs_in_both_orders() {
        let pairs = [
            (
                GridTrackLengthPercentage::LengthPx(0.0),
                GridTrackLengthPercentage::Percentage(0.0),
            ),
            (
                GridTrackLengthPercentage::LengthPx(10.0),
                GridTrackLengthPercentage::LengthPx(20.0),
            ),
            (
                GridTrackLengthPercentage::LengthPx(10.0),
                GridTrackLengthPercentage::Percentage(0.2),
            ),
            (
                GridTrackLengthPercentage::Percentage(0.2),
                GridTrackLengthPercentage::Percentage(1.2),
            ),
        ];

        for (first, second) in pairs {
            assert!(supports_mixed_minimum_cap_pair(&track_list(first, second)));
            assert!(supports_mixed_minimum_cap_pair(&track_list(second, first)));
        }
    }

    #[test]
    fn mixed_minimum_cap_pair_rejects_uncompared_values_and_fit_counts() {
        assert!(!supports_mixed_minimum_cap_pair(&track_list(
            GridTrackLengthPercentage::LengthPx(7.0),
            GridTrackLengthPercentage::Percentage(0.31),
        )));

        let mut three_fit_tracks = track_list(
            GridTrackLengthPercentage::LengthPx(0.0),
            GridTrackLengthPercentage::Percentage(0.0),
        );
        three_fit_tracks.push(GridTrackSize::FitContent(
            GridTrackLengthPercentage::LengthPx(1.0),
        ));
        assert!(!supports_mixed_minimum_cap_pair(&three_fit_tracks));
    }
}
