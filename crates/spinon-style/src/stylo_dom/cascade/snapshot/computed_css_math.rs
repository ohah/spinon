use super::ComputedCssMath;

impl ComputedCssMath {
    /// Root HTML의 제한된 length-percentage calc 허용식을 판정합니다.
    #[doc(hidden)]
    pub fn is_root_html_supported_length_percentage_calc(&self) -> bool {
        let Self::Sum(terms) = self else {
            return false;
        };
        if terms.len() != 2 {
            return false;
        }

        match terms.as_slice() {
            [Self::LengthPx(length), Self::Percentage(percentage)]
            | [Self::Percentage(percentage), Self::LengthPx(length)] => {
                finite_nonnegative(*length) && finite_nonnegative(*percentage)
            }
            _ => false,
        }
    }

    /// C11.4의 제한된 `fit-content(calc(% - px))` 식만 판정합니다.
    #[doc(hidden)]
    pub fn is_root_html_supported_fit_content_subtraction_calc(&self) -> bool {
        let Self::Sum(terms) = self else {
            return false;
        };
        let [Self::Percentage(percentage), Self::Negate(length)] = terms.as_slice() else {
            return false;
        };
        finite_nonnegative(*percentage)
            && matches!(length.as_ref(), Self::LengthPx(value) if finite_nonnegative(*value))
    }

    /// C11.4의 제한된 `fit-content(calc(px - %))` canonical AST만 판정합니다.
    #[doc(hidden)]
    pub fn is_root_html_supported_fit_content_length_minus_percentage_calc(&self) -> bool {
        let Self::Sum(terms) = self else {
            return false;
        };
        let [Self::Percentage(percentage), Self::LengthPx(length)] = terms.as_slice() else {
            return false;
        };
        finite_nonpositive(*percentage) && finite_nonnegative(*length)
    }
}

fn finite_nonnegative(value: f32) -> bool {
    value.is_finite() && value >= 0.0
}

fn finite_nonpositive(value: f32) -> bool {
    value.is_finite() && value <= 0.0
}

#[cfg(test)]
mod tests {
    use super::ComputedCssMath;

    #[test]
    fn root_html_fit_content_calc_requires_two_direct_nonnegative_terms() {
        let supported = [
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(0.5),
                ComputedCssMath::LengthPx(4.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(0.0),
                ComputedCssMath::Percentage(0.0),
            ]),
        ];
        assert!(
            supported
                .iter()
                .all(ComputedCssMath::is_root_html_supported_length_percentage_calc)
        );

        let rejected = [
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(1.0))),
                ComputedCssMath::Percentage(0.5),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(-1.0),
                ComputedCssMath::Percentage(0.5),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(1.0),
                ComputedCssMath::Percentage(-0.5),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(f32::INFINITY),
                ComputedCssMath::Percentage(0.5),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(1.0),
                ComputedCssMath::Percentage(0.5),
                ComputedCssMath::Number(1.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Product(vec![ComputedCssMath::LengthPx(1.0)]),
                ComputedCssMath::Percentage(0.5),
            ]),
        ];
        assert!(
            rejected
                .iter()
                .all(|value| !value.is_root_html_supported_length_percentage_calc())
        );
    }

    #[test]
    fn fit_content_subtraction_admits_only_canonical_percentage_minus_px() {
        let supported = ComputedCssMath::Sum(vec![
            ComputedCssMath::Percentage(0.5),
            ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(4.0))),
        ]);
        assert!(supported.is_root_html_supported_fit_content_subtraction_calc());
        assert!(!supported.is_root_html_supported_length_percentage_calc());

        let rejected = [
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(4.0))),
                ComputedCssMath::Percentage(0.5),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(0.5),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::Percentage(4.0))),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(0.5),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(-4.0))),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(f32::INFINITY),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::LengthPx(4.0))),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(0.5),
                ComputedCssMath::Negate(Box::new(ComputedCssMath::Negate(Box::new(
                    ComputedCssMath::LengthPx(4.0),
                )))),
            ]),
        ];
        assert!(
            rejected
                .iter()
                .all(|value| !value.is_root_html_supported_fit_content_subtraction_calc())
        );
    }

    #[test]
    fn fit_content_length_minus_percentage_admits_only_canonical_shape() {
        let supported = [
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.2),
                ComputedCssMath::LengthPx(20.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.0),
                ComputedCssMath::LengthPx(0.0),
            ]),
        ];
        assert!(
            supported.iter().all(
                ComputedCssMath::is_root_html_supported_fit_content_length_minus_percentage_calc
            )
        );

        let rejected = [
            ComputedCssMath::Sum(vec![
                ComputedCssMath::LengthPx(20.0),
                ComputedCssMath::Percentage(-0.2),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(0.2),
                ComputedCssMath::LengthPx(20.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.2),
                ComputedCssMath::LengthPx(-20.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(f32::NEG_INFINITY),
                ComputedCssMath::LengthPx(20.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.2),
                ComputedCssMath::LengthPx(f32::NAN),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.2),
                ComputedCssMath::LengthPx(20.0),
                ComputedCssMath::Number(1.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Negate(Box::new(ComputedCssMath::Percentage(0.2))),
                ComputedCssMath::LengthPx(20.0),
            ]),
            ComputedCssMath::Sum(vec![
                ComputedCssMath::Percentage(-0.2),
                ComputedCssMath::Product(vec![ComputedCssMath::LengthPx(20.0)]),
            ]),
        ];
        assert!(rejected.iter().all(|value| {
            !value.is_root_html_supported_fit_content_length_minus_percentage_calc()
        }));
    }
}
