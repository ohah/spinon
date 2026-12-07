use super::*;

pub(super) fn supports_only_precompared_pairs(tracks: &[ComputedCssGridTrackSize]) -> bool {
    let mut caps = tracks.iter().filter_map(|track| match track {
        ComputedCssGridTrackSize::FitContent(cap) => Some(cap),
        _ => None,
    });
    let (Some(first), Some(second)) = (caps.next(), caps.next()) else {
        return false;
    };
    if caps.next().is_some() {
        return false;
    }

    let pairs = [
        [
            ComputedCssGridTrackLengthPercentage::LengthPx(0.0),
            ComputedCssGridTrackLengthPercentage::Percentage(0.0),
        ],
        [
            ComputedCssGridTrackLengthPercentage::LengthPx(10.0),
            ComputedCssGridTrackLengthPercentage::LengthPx(20.0),
        ],
        [
            ComputedCssGridTrackLengthPercentage::LengthPx(10.0),
            ComputedCssGridTrackLengthPercentage::Percentage(0.2),
        ],
        [
            ComputedCssGridTrackLengthPercentage::Percentage(0.2),
            ComputedCssGridTrackLengthPercentage::Percentage(1.2),
        ],
    ];
    pairs.iter().any(|pair| {
        (first == &pair[0] && second == &pair[1]) || (first == &pair[1] && second == &pair[0])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracks(
        first: ComputedCssGridTrackLengthPercentage,
        second: ComputedCssGridTrackLengthPercentage,
    ) -> Vec<ComputedCssGridTrackSize> {
        vec![
            ComputedCssGridTrackSize::FitContent(first),
            ComputedCssGridTrackSize::MinContent,
            ComputedCssGridTrackSize::FitContent(second),
            ComputedCssGridTrackSize::MinContent,
            ComputedCssGridTrackSize::MaxContent,
            ComputedCssGridTrackSize::Auto,
        ]
    }

    #[test]
    fn accepts_each_precompared_cap_pair_in_both_track_orders() {
        let pairs = [
            (
                ComputedCssGridTrackLengthPercentage::LengthPx(0.0),
                ComputedCssGridTrackLengthPercentage::Percentage(0.0),
            ),
            (
                ComputedCssGridTrackLengthPercentage::LengthPx(10.0),
                ComputedCssGridTrackLengthPercentage::LengthPx(20.0),
            ),
            (
                ComputedCssGridTrackLengthPercentage::LengthPx(10.0),
                ComputedCssGridTrackLengthPercentage::Percentage(0.2),
            ),
            (
                ComputedCssGridTrackLengthPercentage::Percentage(0.2),
                ComputedCssGridTrackLengthPercentage::Percentage(1.2),
            ),
        ];

        for (first, second) in pairs {
            assert!(supports_only_precompared_pairs(&tracks(
                first.clone(),
                second.clone()
            )));
            assert!(supports_only_precompared_pairs(&tracks(second, first)));
        }
    }

    #[test]
    fn rejects_uncompared_values_and_calculated_caps() {
        assert!(!supports_only_precompared_pairs(&tracks(
            ComputedCssGridTrackLengthPercentage::LengthPx(7.0),
            ComputedCssGridTrackLengthPercentage::Percentage(0.31),
        )));
        assert!(!supports_only_precompared_pairs(&tracks(
            ComputedCssGridTrackLengthPercentage::LengthPx(0.0),
            ComputedCssGridTrackLengthPercentage::Percentage(0.2),
        )));
        assert!(!supports_only_precompared_pairs(&tracks(
            ComputedCssGridTrackLengthPercentage::Calc(ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(10.0),
                ComputedCssMath::LengthPx(1.0),
            ])),
            ComputedCssGridTrackLengthPercentage::Percentage(0.0),
        )));
    }
}
