use super::{ResidualRounding, blink_layout_unit_floor_units, checked_layout_unit_cast};

pub(super) fn blink_layout_unit_round_total_from_parts(
    floor_total: i64,
    fractional_total_units: f64,
    residual_rounding: ResidualRounding,
) -> Option<i64> {
    if floor_total < 0 || !fractional_total_units.is_finite() || fractional_total_units < 0.0 {
        return None;
    }
    let rounded_fractional_units = match residual_rounding {
        ResidualRounding::Nearest
        | ResidualRounding::NearestAutoLaterTrack
        | ResidualRounding::NearestFiveFitAutoLaterTrack
        | ResidualRounding::NearestAutoMinimumFitCapFirst
        | ResidualRounding::NearestAutoMinimumLaterTie => fractional_total_units.round(),
        ResidualRounding::Up
        | ResidualRounding::UpAutoLaterTrack
        | ResidualRounding::UpLaterTrack
        | ResidualRounding::UpFiveFitAutoLaterTrack => fractional_total_units.ceil(),
    };
    floor_total.checked_add(checked_layout_unit_cast(rounded_fractional_units)?)
}

pub(super) fn blink_layout_unit_round_total_from_rows(
    row_sizes: &[f32],
    residual_rounding: ResidualRounding,
) -> Option<i64> {
    let mut floor_total = 0_i64;
    let mut fractional_total_units = 0.0_f64;
    for &row_size in row_sizes {
        let floor_units = blink_layout_unit_floor_units(row_size)?;
        floor_total = floor_total.checked_add(floor_units)?;
        let fractional_units = f64::from(row_size) * 64.0 - floor_units as f64;
        if !(0.0..1.0).contains(&fractional_units) {
            return None;
        }
        fractional_total_units += fractional_units;
        if !fractional_total_units.is_finite() {
            return None;
        }
    }
    blink_layout_unit_round_total_from_parts(floor_total, fractional_total_units, residual_rounding)
}
