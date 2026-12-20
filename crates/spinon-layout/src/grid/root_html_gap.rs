use crate::{
    GridTrackMaxSizingFunction, GridTrackMinSizingFunction, GridTrackSize, LayoutCssMathProperty,
    LayoutCssMathValue, LayoutDimension, LayoutError, LayoutLengthPercentage, LayoutStyle,
};

pub fn resolve_root_html_gap_px(
    node: spinon_core::NodeId,
    property: &'static str,
    gap: LayoutLengthPercentage,
    style: LayoutStyle,
    css_math: &[LayoutCssMathValue],
) -> Result<f32, LayoutError> {
    let (basis, min_size, max_size, min_property, max_property) = match property {
        "row-gap" => (
            style.height,
            style.min_height,
            style.max_height,
            "min-height",
            "max-height",
        ),
        "column-gap" => (
            style.width,
            style.min_width,
            style.max_width,
            "min-width",
            "max-width",
        ),
        _ => return Err(LayoutError::InvalidGridTrack { node, property }),
    };
    let math_property = match property {
        "row-gap" => LayoutCssMathProperty::RowGap,
        "column-gap" => LayoutCssMathProperty::ColumnGap,
        _ => return Err(LayoutError::InvalidGridTrack { node, property }),
    };
    let value = match gap {
        LayoutLengthPercentage::LengthPx(value) if value.is_finite() && value >= 0.0 => value,
        LayoutLengthPercentage::Percentage(value) if value.is_finite() && value >= 0.0 => {
            let LayoutDimension::Fixed(basis) = basis else {
                return Err(LayoutError::InvalidGridTrack { node, property });
            };
            if !basis.is_finite() || basis < 0.0 {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
            if min_size != LayoutDimension::Auto {
                return Err(LayoutError::UnsupportedGridContainerStyle {
                    node,
                    property: min_property,
                });
            }
            if max_size != LayoutDimension::Auto {
                return Err(LayoutError::UnsupportedGridContainerStyle {
                    node,
                    property: max_property,
                });
            }
            let resolved = f64::from(value) * f64::from(basis);
            if !resolved.is_finite() || resolved > f64::from(f32::MAX) {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
            resolved as f32
        }
        LayoutLengthPercentage::Calc(id) => {
            let Some(value) = css_math.iter().find(|value| value.id == id) else {
                return Err(LayoutError::MissingCssMath { node, property, id });
            };
            if value.node_id != node || value.property != math_property {
                return Err(LayoutError::CssMathBindingMismatch { node, property, id });
            }
            let contains_percentage = value
                .contains_percentage()
                .map_err(|reason| value.error(reason))?;
            let calculation_basis = if contains_percentage {
                if min_size != LayoutDimension::Auto {
                    return Err(LayoutError::UnsupportedGridContainerStyle {
                        node,
                        property: min_property,
                    });
                }
                if max_size != LayoutDimension::Auto {
                    return Err(LayoutError::UnsupportedGridContainerStyle {
                        node,
                        property: max_property,
                    });
                }
                let LayoutDimension::Fixed(basis) = basis else {
                    return Err(LayoutError::InvalidGridTrack { node, property });
                };
                if !basis.is_finite() || basis < 0.0 {
                    return Err(LayoutError::InvalidGridTrack { node, property });
                }
                basis
            } else {
                // Length-only CSS math has no percentage basis requirement.
                0.0
            };
            value
                .resolve(calculation_basis)
                .map_err(|reason| value.error(reason))?
        }
        _ => return Err(LayoutError::InvalidGridTrack { node, property }),
    };
    Ok(value)
}

pub(super) fn track_extent(
    node: spinon_core::NodeId,
    property: &'static str,
    track: GridTrackSize,
    basis: LayoutDimension,
) -> Result<f64, LayoutError> {
    match track {
        GridTrackSize::LengthPx(value) if value.is_finite() && value >= 0.0 => Ok(f64::from(value)),
        GridTrackSize::Percentage(value) if value.is_finite() && value >= 0.0 => {
            let LayoutDimension::Fixed(basis) = basis else {
                return Err(LayoutError::InvalidGridTrack { node, property });
            };
            if !basis.is_finite() || basis < 0.0 {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
            let resolved = f64::from(value) * f64::from(basis);
            if !resolved.is_finite() || resolved > f64::from(f32::MAX) {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
            Ok(resolved)
        }
        GridTrackSize::Fraction(value) if value.is_finite() && value >= 0.0 => Ok(0.0),
        GridTrackSize::MinMax { min, max } => {
            if min == GridTrackMinSizingFunction::Auto {
                return match max {
                    GridTrackMaxSizingFunction::Fraction(value)
                        if value.is_finite() && value >= 0.0 =>
                    {
                        // The automatic base is content-derived and is sized by Taffy after item
                        // contributions are available. This preflight counts only fixed extents.
                        Ok(0.0)
                    }
                    _ => Err(LayoutError::InvalidGridTrack { node, property }),
                };
            }
            let Some(minimum) = resolve_root_html_track_breadth(min, basis) else {
                return Err(LayoutError::InvalidGridTrack { node, property });
            };
            if !minimum.is_finite() || minimum < 0.0 {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
            let maximum = match max {
                GridTrackMaxSizingFunction::LengthPx(value)
                    if value.is_finite() && value >= 0.0 =>
                {
                    f64::from(value)
                }
                GridTrackMaxSizingFunction::Percentage(value)
                    if value.is_finite() && value >= 0.0 =>
                {
                    let LayoutDimension::Fixed(basis) = basis else {
                        return Err(LayoutError::InvalidGridTrack { node, property });
                    };
                    if !basis.is_finite() || basis < 0.0 {
                        return Err(LayoutError::InvalidGridTrack { node, property });
                    }
                    f64::from(value) * f64::from(basis)
                }
                GridTrackMaxSizingFunction::Fraction(value)
                    if value.is_finite() && value >= 0.0 =>
                {
                    minimum
                }
                _ => return Err(LayoutError::InvalidGridTrack { node, property }),
            };
            if !maximum.is_finite() || maximum < 0.0 {
                return Err(LayoutError::InvalidGridTrack { node, property });
            }
            Ok(minimum.max(maximum))
        }
        _ => Err(LayoutError::InvalidGridTrack { node, property }),
    }
}

fn resolve_root_html_track_breadth(
    breadth: GridTrackMinSizingFunction,
    basis: LayoutDimension,
) -> Option<f64> {
    match breadth {
        GridTrackMinSizingFunction::LengthPx(value) if value.is_finite() && value >= 0.0 => {
            Some(f64::from(value))
        }
        GridTrackMinSizingFunction::Percentage(value) if value.is_finite() && value >= 0.0 => {
            let LayoutDimension::Fixed(basis) = basis else {
                return None;
            };
            (basis.is_finite() && basis >= 0.0).then_some(f64::from(value) * f64::from(basis))
        }
        _ => None,
    }
}

pub(super) fn validate_extent(
    node: spinon_core::NodeId,
    property: &'static str,
    extent: f64,
) -> Result<(), LayoutError> {
    if extent.is_finite() && extent <= f64::from(f32::MAX) {
        Ok(())
    } else {
        Err(LayoutError::InvalidGridTrack { node, property })
    }
}

/// 고정 길이 트랙과 간격을 합친 축 길이까지 레이아웃에 전달할 수 있어야 합니다.
pub(super) fn validate_alignment_gap(
    node: spinon_core::NodeId,
    property: LayoutCssMathProperty,
    track_property: &'static str,
    tracks: &[GridTrackSize],
    gap: LayoutLengthPercentage,
    css_math: &super::root_html_column::CssMathIndex<'_>,
) -> Result<(), LayoutError> {
    let gap_property = property.name();
    let invalid = LayoutError::InvalidGridTrack {
        node,
        property: gap_property,
    };
    let px = match gap {
        LayoutLengthPercentage::LengthPx(value) => value,
        LayoutLengthPercentage::Calc(id) => {
            let value = css_math.get(&id).ok_or(LayoutError::MissingCssMath {
                node,
                property: gap_property,
                id,
            })?;
            if value.node_id != node || value.property != property {
                return Err(LayoutError::CssMathBindingMismatch {
                    node,
                    property: gap_property,
                    id,
                });
            }
            // 고정 트랙 정렬은 길이만 받는다. 백분율 기준을 임의로 0으로 바꾸지 않는다.
            if value
                .contains_percentage()
                .map_err(|reason| value.error(reason))?
            {
                return Err(invalid);
            }
            value.resolve(0.0).map_err(|reason| value.error(reason))?
        }
        _ => return Err(invalid),
    };
    if !px.is_finite() || px < 0.0 {
        return Err(invalid);
    }
    validate_track_extent(
        node,
        track_property,
        gap_property,
        tracks,
        px,
        tracks.len(),
        LayoutDimension::Auto,
    )
}

pub(super) fn validate_track_extent(
    node: spinon_core::NodeId,
    property: &'static str,
    gap_property: &'static str,
    tracks: &[GridTrackSize],
    gap: f32,
    required_tracks: usize,
    basis: LayoutDimension,
) -> Result<(), LayoutError> {
    let gap_extent = f64::from(gap) * required_tracks.saturating_sub(1) as f64;
    validate_extent(node, gap_property, gap_extent)?;
    let mut extent = gap_extent;
    for track in tracks {
        extent += track_extent(node, property, *track, basis)?;
        validate_extent(node, property, extent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
