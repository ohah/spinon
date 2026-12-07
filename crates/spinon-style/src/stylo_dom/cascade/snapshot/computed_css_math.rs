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

        let mut has_length = false;
        let mut has_percentage = false;
        for term in terms {
            match term {
                Self::LengthPx(value) if value.is_finite() && *value >= 0.0 && !has_length => {
                    has_length = true;
                }
                Self::Percentage(value)
                    if value.is_finite() && *value >= 0.0 && !has_percentage =>
                {
                    has_percentage = true;
                }
                _ => return false,
            }
        }
        has_length && has_percentage
    }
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
}
