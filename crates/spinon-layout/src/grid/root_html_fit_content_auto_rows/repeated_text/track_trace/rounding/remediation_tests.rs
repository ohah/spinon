use super::{
    ResidualRounding, RowRoundingPolicy, TotalRounding, blink_layout_unit_ceil_units,
    blink_layout_unit_distribute_rows_from_stages, blink_layout_unit_floor_units,
    blink_layout_unit_growth_potential_units, blink_layout_unit_round_total_from_parts,
    blink_layout_unit_round_total_from_rows, blink_layout_unit_stretch_auto_rows,
    checked_layout_unit_cast, checked_layout_unit_prefix_sums,
    restore_missing_residual_units_inner, sum_nonnegative_layout_units,
};
use crate::{
    GridAutoRows, GridContainerInput, GridTrackSize, LayoutFrame, LayoutGridTrackSizingTrackState,
};

fn tracks(base_sizes: &[f32]) -> Vec<LayoutGridTrackSizingTrackState> {
    base_sizes
        .iter()
        .enumerate()
        .map(|(index, base_size)| LayoutGridTrackSizingTrackState {
            internal_index: (index as u16) * 2 + 1,
            is_gutter: false,
            is_collapsed: false,
            base_size: *base_size,
            growth_limit: Some(*base_size),
            infinitely_growable: false,
        })
        .collect()
}

fn auto_container() -> GridContainerInput {
    GridContainerInput {
        auto_rows: GridAutoRows::TrackList(vec![GridTrackSize::Auto]),
        ..GridContainerInput::default()
    }
}

fn frame() -> LayoutFrame {
    LayoutFrame {
        x: 0.0,
        y: 0.0,
        width: 40.0,
        height: 220.0,
    }
}

#[test]
fn total_rounding_policy_matches_four_fit_observation_and_preserves_legacy_mapping() {
    const FRACTIONAL_TOTAL_UNITS: f64 = 1.000_061_035_156_25;
    assert_eq!(
        blink_layout_unit_round_total_from_parts(
            5759,
            FRACTIONAL_TOTAL_UNITS,
            TotalRounding::Nearest,
        ),
        Some(5760)
    );
    assert_eq!(
        blink_layout_unit_round_total_from_parts(5759, FRACTIONAL_TOTAL_UNITS, TotalRounding::Up),
        Some(5761)
    );

    let observed_rows = [
        10.0,
        0.0,
        10.0,
        30.0,
        f32::from_bits(1_096_111_445),
        f32::from_bits(1_104_500_054),
        0.0,
    ];
    assert_eq!(
        blink_layout_unit_round_total_from_rows(&observed_rows, TotalRounding::Nearest),
        Some(5760)
    );
    assert_eq!(
        blink_layout_unit_round_total_from_rows(&observed_rows, TotalRounding::Up),
        Some(5761)
    );

    for (residual, expected) in [
        (ResidualRounding::Nearest, TotalRounding::Nearest),
        (ResidualRounding::Up, TotalRounding::Up),
        (ResidualRounding::UpAutoLaterTrack, TotalRounding::Up),
        (ResidualRounding::UpLaterTrack, TotalRounding::Up),
        (
            ResidualRounding::NearestAutoMinimumFitCapFirst,
            TotalRounding::Nearest,
        ),
        (
            ResidualRounding::NearestAutoMinimumLaterTie,
            TotalRounding::Nearest,
        ),
        (ResidualRounding::UpFiveFitAutoLaterTrack, TotalRounding::Up),
        (
            ResidualRounding::NearestFiveFitAutoLaterTrack,
            TotalRounding::Nearest,
        ),
        (
            ResidualRounding::NearestAutoLaterTrack,
            TotalRounding::Nearest,
        ),
    ] {
        assert_eq!(residual.default_total_rounding(), expected);
    }
}

#[test]
fn total_rounding_policy_keeps_up_later_track_residual_order() {
    let row_sizes = [0.4_f32 / 64.0; 3];
    let row_tracks = tracks(&row_sizes);
    let container = auto_container();
    let nearest = super::blink_layout_unit_distribute_rows_from_stages_inner(
        &container,
        frame(),
        &row_sizes,
        &row_tracks,
        &row_tracks,
        RowRoundingPolicy::new(ResidualRounding::UpLaterTrack, TotalRounding::Nearest),
        false,
    )
    .expect("nearest total policy allocates one residual unit");
    let up = super::blink_layout_unit_distribute_rows_from_stages_inner(
        &container,
        frame(),
        &row_sizes,
        &row_tracks,
        &row_tracks,
        RowRoundingPolicy::new(ResidualRounding::UpLaterTrack, TotalRounding::Up),
        false,
    )
    .expect("up total policy allocates two residual units");

    assert_eq!(nearest.units, vec![0, 0, 1]);
    assert_eq!(up.units, vec![0, 1, 1]);
}

#[test]
fn auto_track_residual_policy_prefers_auto_only_after_growth_potential_ties() {
    let mut equal_potentials = [
        (6, Some(853), false),
        (5, Some(853), true),
        (4, Some(853), false),
    ];
    super::sort_residual_growth_potentials(
        &mut equal_potentials,
        ResidualRounding::UpAutoLaterTrack,
    );
    assert_eq!(
        equal_potentials
            .iter()
            .map(|candidate| candidate.0)
            .collect::<Vec<_>>(),
        vec![4, 6, 5],
        "an auto row sorts after non-auto rows when growth potential ties"
    );
    assert_eq!(
        equal_potentials
            .iter()
            .rev()
            .take(1)
            .map(|candidate| candidate.0)
            .collect::<Vec<_>>(),
        vec![5],
        "the tied auto row receives the residual unit"
    );

    let mut differing_potentials = [
        (5, Some(853), true),
        (4, Some(854), false),
        (6, Some(853), false),
    ];
    super::sort_residual_growth_potentials(
        &mut differing_potentials,
        ResidualRounding::UpAutoLaterTrack,
    );
    assert_eq!(
        differing_potentials
            .iter()
            .rev()
            .take(1)
            .map(|candidate| candidate.0)
            .collect::<Vec<_>>(),
        vec![4],
        "a larger non-auto growth potential outranks an auto row"
    );

    let mut same_kind_tie = [(6, Some(853), false), (4, Some(853), false)];
    super::sort_residual_growth_potentials(&mut same_kind_tie, ResidualRounding::UpAutoLaterTrack);
    assert_eq!(
        same_kind_tie
            .iter()
            .rev()
            .take(1)
            .map(|candidate| candidate.0)
            .collect::<Vec<_>>(),
        vec![6],
        "row-index ordering remains the tie-break for rows of the same kind"
    );
}

#[test]
fn total_rounding_policy_handles_exact_half_and_adjacent_values() {
    let below_half = f64::from_bits(0.5_f64.to_bits() - 1);
    let above_half = f64::from_bits(0.5_f64.to_bits() + 1);

    assert_eq!(
        blink_layout_unit_round_total_from_parts(10, below_half, TotalRounding::Nearest),
        Some(10)
    );
    assert_eq!(
        blink_layout_unit_round_total_from_parts(10, 0.5, TotalRounding::Nearest),
        Some(11),
        "Rust nearest rounding keeps its existing half-away-from-zero behavior"
    );
    assert_eq!(
        blink_layout_unit_round_total_from_parts(10, above_half, TotalRounding::Nearest),
        Some(11)
    );
    assert_eq!(
        blink_layout_unit_round_total_from_parts(10, 0.5, TotalRounding::Up),
        Some(11)
    );
}

#[test]
fn row_unit_sum_rejects_negative_values_and_i64_overflow() {
    assert_eq!(sum_nonnegative_layout_units(&[640, 1280]), Some(1920));
    assert_eq!(sum_nonnegative_layout_units(&[-1]), None);
    assert_eq!(sum_nonnegative_layout_units(&[i64::MAX, 1]), None);
}

#[test]
fn layout_unit_float_conversions_reject_saturating_i64_casts() {
    let in_range = 2.0_f32.powi(56);
    let out_of_range = 2.0_f32.powi(57);
    assert!(checked_layout_unit_cast(f64::from(in_range) * 64.0).is_some());
    assert!(blink_layout_unit_floor_units(in_range).is_some());
    assert!(blink_layout_unit_floor_units(out_of_range).is_none());
    assert!(
        blink_layout_unit_round_total_from_rows(&[out_of_range], TotalRounding::Nearest).is_none()
    );
    assert!(blink_layout_unit_ceil_units(f64::from(out_of_range)).is_none());
    assert!(super::fit_content_span_sizing::layout_unit_from_px(out_of_range).is_none());
    assert!(blink_layout_unit_growth_potential_units(1.0, out_of_range).is_none());
}

#[test]
fn layout_unit_rounding_does_not_drift_at_large_exact_boundaries() {
    const EXACT_UNITS: i64 = 2_097_152;
    let exact = 32_768.0_f32;
    let just_below = f32::from_bits(exact.to_bits() - 1);
    let just_above = f32::from_bits(exact.to_bits() + 1);

    assert_eq!(f64::from(just_above) * 64.0, EXACT_UNITS as f64 + 0.25);
    assert_eq!(
        blink_layout_unit_floor_units(just_below),
        Some(EXACT_UNITS - 1)
    );
    assert_eq!(blink_layout_unit_floor_units(exact), Some(EXACT_UNITS));
    assert_eq!(blink_layout_unit_floor_units(just_above), Some(EXACT_UNITS));
    assert_eq!(
        blink_layout_unit_ceil_units(f64::from(just_below)),
        Some(EXACT_UNITS)
    );
    assert_eq!(
        blink_layout_unit_ceil_units(f64::from(exact)),
        Some(EXACT_UNITS)
    );
    assert_eq!(
        blink_layout_unit_ceil_units(f64::from(just_above)),
        Some(EXACT_UNITS + 1)
    );
    assert_eq!(
        blink_layout_unit_round_total_from_rows(&[exact], TotalRounding::Up),
        Some(EXACT_UNITS)
    );
    assert!(super::blink_layout_unit_is_fractional(just_below));
    assert!(!super::blink_layout_unit_is_fractional(exact));
    assert!(super::blink_layout_unit_is_fractional(just_above));
}

#[test]
fn row_total_rounding_keeps_small_layout_units_after_a_large_row() {
    let large = 2.0_f32.powi(56);
    let small = 1.0_f32 / 64.0;
    let row_sizes = [large, small];
    let expected_total = (1_i64 << 62) + 1;

    assert_eq!(
        row_sizes.iter().map(|row| f64::from(*row)).sum::<f64>(),
        f64::from(large),
        "the naive pixel sum loses the small row at this magnitude"
    );
    assert_eq!(
        blink_layout_unit_round_total_from_rows(&row_sizes, TotalRounding::Nearest),
        Some(expected_total)
    );
    assert_eq!(
        blink_layout_unit_round_total_from_rows(&row_sizes, TotalRounding::Up),
        Some(expected_total)
    );

    let fractional_rows = [0.4_f32 / 64.0, 0.4_f32 / 64.0];
    assert_eq!(
        blink_layout_unit_round_total_from_rows(&fractional_rows, TotalRounding::Nearest),
        Some(1),
        "fractional units are combined before the total is rounded"
    );

    let row_tracks = tracks(&row_sizes);
    let enclosing_frame = LayoutFrame {
        height: f32::from_bits(large.to_bits() + 1),
        ..frame()
    };
    assert_eq!(
        blink_layout_unit_distribute_rows_from_stages(
            &auto_container(),
            enclosing_frame,
            &row_sizes,
            &row_tracks,
            &row_tracks,
            ResidualRounding::Nearest,
        ),
        Some(vec![1_i64 << 62, 1]),
        "the production residual allocator preserves both representable rows"
    );
}

#[test]
fn layout_unit_conversions_reject_negative_and_non_finite_inputs() {
    for invalid in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(blink_layout_unit_floor_units(invalid).is_none());
        assert!(super::fit_content_span_sizing::layout_unit_from_px(invalid).is_none());
        assert!(blink_layout_unit_growth_potential_units(invalid, 2.0).is_none());
    }
    for invalid in [-1.0_f32, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(
            blink_layout_unit_round_total_from_rows(&[invalid], TotalRounding::Nearest).is_none()
        );
    }
    for invalid in [-1.0_f64, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(blink_layout_unit_ceil_units(invalid).is_none());
    }
    assert_eq!(
        blink_layout_unit_growth_potential_units(1.0, f32::INFINITY),
        Some(None),
        "positive infinity remains the unbounded-growth sentinel"
    );
}

#[test]
fn row_unit_prefix_offsets_reject_negative_values_and_overflow() {
    assert_eq!(
        checked_layout_unit_prefix_sums(&[320, 640]),
        Some(vec![0, 320, 960])
    );
    assert_eq!(checked_layout_unit_prefix_sums(&[i64::MAX, 1]), None);
    assert_eq!(checked_layout_unit_prefix_sums(&[1, -1]), None);
}

#[test]
fn row_distribution_fails_closed_when_representable_floors_overflow_the_total() {
    let huge_row = 2.0_f32.powi(56);
    assert!(huge_row.is_finite());
    let row_floor_units = blink_layout_unit_floor_units(huge_row).unwrap();
    assert_eq!(
        sum_nonnegative_layout_units(&[row_floor_units, row_floor_units]),
        None,
        "each row is representable but their checked total is not"
    );
    let row_sizes = [huge_row, huge_row];
    let row_tracks = tracks(&row_sizes);

    assert_eq!(
        blink_layout_unit_distribute_rows_from_stages(
            &auto_container(),
            frame(),
            &row_sizes,
            &row_tracks,
            &row_tracks,
            ResidualRounding::Nearest,
        ),
        None,
        "individually representable rows that overflow the LayoutUnit total are rejected"
    );
}

#[test]
fn row_distribution_rejects_a_single_out_of_range_finite_row() {
    let single_huge_row = [2.0_f32.powi(57)];
    let single_huge_track = tracks(&single_huge_row);
    assert_eq!(
        blink_layout_unit_distribute_rows_from_stages(
            &auto_container(),
            frame(),
            &single_huge_row,
            &single_huge_track,
            &single_huge_track,
            ResidualRounding::Nearest,
        ),
        None,
        "one finite row beyond the representable LayoutUnit range is rejected"
    );
}

#[test]
fn restoration_and_auto_stretch_reject_overflowing_row_unit_vectors() {
    assert!(
        restore_missing_residual_units_inner(vec![i64::MAX, 1], &[i64::MAX, 1], i64::MIN, false,)
            .is_none(),
        "overflowing vectors cannot be made to match a wrapped negative total"
    );
    assert!(
        restore_missing_residual_units_inner(vec![3, 0], &[1, 1], 2, false).is_none(),
        "restoration rejects a simulated total that already exceeds the target"
    );
    assert_eq!(
        blink_layout_unit_stretch_auto_rows(&auto_container(), 220.0, vec![i64::MAX, 1]),
        None,
        "auto stretch rejects a row-unit total that cannot be represented"
    );
}
