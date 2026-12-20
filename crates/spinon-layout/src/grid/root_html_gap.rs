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
    gap_property: &'static str,
    track_property: &'static str,
    tracks: &[GridTrackSize],
    gap: LayoutLengthPercentage,
) -> Result<(), LayoutError> {
    let LayoutLengthPercentage::LengthPx(px) = gap else {
        return Err(LayoutError::InvalidGridTrack {
            node,
            property: gap_property,
        });
    };
    if !px.is_finite() || px < 0.0 {
        return Err(LayoutError::InvalidGridTrack {
            node,
            property: gap_property,
        });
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
mod tests {
    use super::*;
    use crate::{LayoutCalcId, LayoutCssMath};

    #[test]
    fn alignment_gap_rejects_invalid_units_and_unrepresentable_total_extent() {
        use LayoutLengthPercentage::{Auto, Calc, LengthPx, Percentage};

        let node = spinon_core::NodeId::new(1).unwrap();
        let check = |tracks: &[GridTrackSize], gap| {
            validate_alignment_gap(node, "row-gap", "grid-template-rows", tracks, gap)
        };
        let tracks = [GridTrackSize::LengthPx(30.); 3];
        for gap in [
            Auto,
            Percentage(0.1),
            Calc(LayoutCalcId(1)),
            LengthPx(-1.),
            LengthPx(f32::NAN),
            LengthPx(f32::INFINITY),
            LengthPx(f32::MAX),
        ] {
            assert_eq!(
                check(&tracks, gap),
                Err(LayoutError::InvalidGridTrack {
                    node,
                    property: "row-gap"
                })
            );
        }
        let huge = [GridTrackSize::LengthPx(f32::MAX / 2.); 2];
        assert_eq!(
            check(&huge, LengthPx(f32::MAX / 2.)),
            Err(LayoutError::InvalidGridTrack {
                node,
                property: "grid-template-rows"
            })
        );
        assert_eq!(check(&tracks[..1], LengthPx(f32::MAX)), Ok(()));
        assert_eq!(check(&tracks, LengthPx(0.)), Ok(()));
        assert_eq!(check(&tracks, LengthPx(2.5)), Ok(()));
    }

    #[test]
    fn pure_length_math_gap_does_not_need_a_definite_axis_size() {
        let node = spinon_core::NodeId::new(1).unwrap();
        let math = LayoutCssMathValue {
            id: LayoutCalcId(1),
            node_id: node,
            property: LayoutCssMathProperty::RowGap,
            expression: LayoutCssMath::Sum(vec![
                LayoutCssMath::LengthPx(5.0),
                LayoutCssMath::LengthPx(7.0),
            ]),
        };

        let gap = resolve_root_html_gap_px(
            node,
            "row-gap",
            LayoutLengthPercentage::Calc(math.id),
            LayoutStyle::default(),
            &[math],
        );

        assert_eq!(gap, Ok(12.0));
    }

    #[test]
    fn percentage_math_gap_requires_a_definite_axis_size() {
        let node = spinon_core::NodeId::new(1).unwrap();
        let math = LayoutCssMathValue {
            id: LayoutCalcId(1),
            node_id: node,
            property: LayoutCssMathProperty::RowGap,
            expression: LayoutCssMath::Sum(vec![
                LayoutCssMath::Percentage(0.05),
                LayoutCssMath::LengthPx(2.0),
            ]),
        };

        let gap = resolve_root_html_gap_px(
            node,
            "row-gap",
            LayoutLengthPercentage::Calc(math.id),
            LayoutStyle::default(),
            &[math],
        );

        assert!(matches!(
            gap,
            Err(LayoutError::InvalidGridTrack {
                node: error_node,
                property: "row-gap"
            }) if error_node == node
        ));
    }

    #[test]
    fn math_gap_requires_a_matching_id_node_and_property() {
        let node = spinon_core::NodeId::new(1).unwrap();
        let other_node = spinon_core::NodeId::new(2).unwrap();
        let id = LayoutCalcId(1);
        let missing = resolve_root_html_gap_px(
            node,
            "row-gap",
            LayoutLengthPercentage::Calc(id),
            LayoutStyle::default(),
            &[],
        );
        assert!(matches!(
            missing,
            Err(LayoutError::MissingCssMath {
                node: error_node,
                property: "row-gap",
                id: error_id,
            }) if error_node == node && error_id == id
        ));

        for (owner, property) in [
            (other_node, LayoutCssMathProperty::RowGap),
            (node, LayoutCssMathProperty::ColumnGap),
        ] {
            let math = LayoutCssMathValue {
                id,
                node_id: owner,
                property,
                expression: LayoutCssMath::LengthPx(12.0),
            };
            let mismatch = resolve_root_html_gap_px(
                node,
                "row-gap",
                LayoutLengthPercentage::Calc(id),
                LayoutStyle::default(),
                &[math],
            );
            assert!(matches!(
                mismatch,
                Err(LayoutError::CssMathBindingMismatch {
                    node: error_node,
                    property: "row-gap",
                    id: error_id,
                }) if error_node == node && error_id == id
            ));
        }
    }
}
