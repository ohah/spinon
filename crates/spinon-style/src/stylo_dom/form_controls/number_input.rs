//! 숫자 입력의 범위와 간격을 같은 십진수로 판정한다.
use spinon_core::HostElement;

// 값은 계수 × 10^지수다. 0 이외에는 절댓값을 18자리로 맞춰 지수부터 비교한다.
#[derive(Clone, Copy, Default)]
struct Decimal {
    coefficient: i64,
    exponent: i32,
}

impl Decimal {
    const ONE: Self = Self {
        coefficient: 100_000_000_000_000_000,
        exponent: -17,
    };

    fn normalized(coefficient: i64, exponent: i32) -> Self {
        if coefficient == 0 {
            return Self::default();
        }
        let shift = 17 - coefficient.unsigned_abs().ilog10() as i32;
        let coefficient = if shift < 0 {
            coefficient / 10
        } else {
            coefficient * 10_i64.pow(shift as u32)
        };
        Self {
            coefficient,
            exponent: exponent - shift,
        }
    }

    fn parse(text: &str) -> Option<Self> {
        if !HostElement::is_number_text(text) {
            return None;
        }
        let (mantissa, power) = text.split_once(['e', 'E']).unwrap_or((text, "0"));
        let power = power.parse::<i32>().unwrap_or(i32::MIN);
        let unsigned = mantissa.trim_start_matches('-');
        let (integer, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        let integer = integer.trim_start_matches('0');
        let used = (integer.len() + fraction.len()).min(18);
        let mut coefficient = 0;
        for digit in integer.bytes().chain(fraction.bytes()).take(used) {
            coefficient = coefficient * 10 + i64::from(digit - b'0');
        }
        let exponent = power.saturating_add(integer.len() as i32 - used as i32);
        if exponent < -1023 {
            return Some(Self::default());
        }
        if text.starts_with('-') {
            coefficient = -coefficient;
        }
        Some(Self::normalized(coefficient, exponent))
    }

    fn less(self, other: Self) -> bool {
        if self.coefficient.signum() != other.coefficient.signum() {
            return self.coefficient < other.coefficient;
        }
        let abs = |n: Self| (n.exponent, n.coefficient.unsigned_abs());
        if self.coefficient < 0 {
            abs(self) > abs(other)
        } else {
            abs(self) < abs(other)
        }
    }

    fn distance(self, other: Self) -> Self {
        if self.coefficient == 0 || other.coefficient == 0 {
            let n = if self.coefficient == 0 { other } else { self };
            return Self {
                coefficient: n.coefficient.abs(),
                ..n
            };
        }
        let common = self.exponent.max(other.exponent);
        let aligned = |n: Self| n.coefficient / 10_i64.pow((common - n.exponent).min(18) as u32);
        Self::normalized((aligned(self) - aligned(other)).abs(), common)
    }

    fn off_step(self, base: Self, step: Self) -> bool {
        let distance = self.distance(base);
        let shift = distance.exponent - step.exponent;
        // 크기 차이가 이 범위를 벗어나면 허용 오차 안이거나 간격을 구분할 수 없다.
        if distance.coefficient == 0 || !(-8..=16).contains(&shift) {
            return false;
        }
        let value = i128::from(distance.coefficient) * 10_i128.pow(shift.max(0) as u32);
        let unit = i128::from(step.coefficient) * 10_i128.pow((-shift).max(0) as u32);
        if shift >= 15 && value > unit * (1_i128 << 53) {
            return false;
        }
        // 가장 가까운 배수에서 간격의 2^-24까지는 허용한다. 중간에 이진 실수로 반올림하지 않는다.
        let rest = value % unit;
        rest.min(unit - rest) * (1_i128 << 24) > unit
    }
}

#[derive(Default)]
pub(super) struct Constraints {
    pub(super) range_applicable: bool,
    pub(super) underflow: bool,
    pub(super) overflow: bool,
    pub(super) mismatch: bool,
}

pub(super) fn constraints<'a>(
    value: &[u16],
    attr: impl Fn(&str) -> Option<&'a str>,
) -> Constraints {
    let read = |name| attr(name).and_then(Decimal::parse);
    let min = read("min");
    let max = read("max");
    let mut state = Constraints {
        // Chrome에서 숫자가 비어 있으면 경계가 없어도 :in-range에 해당한다.
        range_applicable: value.is_empty() || min.is_some() || max.is_some(),
        ..Constraints::default()
    };
    let Some(number) = String::from_utf16(value)
        .ok()
        .as_deref()
        .and_then(Decimal::parse)
    else {
        return state;
    };
    state.underflow = min.is_some_and(|low| number.less(low));
    state.overflow = max.is_some_and(|high| high.less(number));
    if !attr("step").is_some_and(|s| s.eq_ignore_ascii_case("any")) {
        let step = read("step")
            .filter(|s| s.coefficient > 0)
            .unwrap_or(Decimal::ONE);
        let base = min.or_else(|| read("value")).unwrap_or_default();
        state.mismatch = number.off_step(base, step);
    }
    state
}
