use super::for_engine;
use crate::CssMediaEnvironment;

/// 엔진이 읽을 조건입니다. 채운 빈칸은 뺍니다.
fn converted(prelude: &str, reduced_motion: bool) -> String {
    let environment = CssMediaEnvironment {
        reduced_motion,
        ..CssMediaEnvironment::MOBILE
    };
    let source = format!("@media {prelude} {{ p {{ color: red }} }}");
    let (css, undecided) = for_engine(source.clone(), environment);
    assert_eq!(css.len(), source.len());
    assert_eq!(undecided, []);
    let condition = css["@media ".len()..].split('{').next().unwrap();
    condition
        .replace("  ", "")
        .replace(" )", ")")
        .trim()
        .to_owned()
}

#[test]
fn known_features_become_constant_answers() {
    for (prelude, expected) in [
        ("(color)", "(width)"),
        ("(monochrome)", "(scan)"),
        ("(min-color: 8)", "(width)"),
        ("(max-color:7)", "(scan)"),
        ("(4 <= color < 9)", "(width)"),
        ("(color > 8)", "(scan)"),
        ("(grid: 0)", "(width)"),
        ("(color-gamut: p3), print", "(scan), print"),
        ("not (forced-colors: active)", "not (scan)"),
        (
            "screen and ((update: fast) or (scripting))",
            "screen and ((width) or (width))",
        ),
        (
            "(-moz-device-pixel-ratio: 2)",
            "(xmoz-device-pixel-ratio: 2)",
        ),
    ] {
        assert_eq!(converted(prelude, false), expected, "{prelude}");
    }
}

#[test]
fn reduced_motion_follows_the_device() {
    for (prelude, still, moving) in [
        ("(prefers-reduced-motion)", "(width)", "(scan)"),
        ("(prefers-reduced-motion: reduce)", "(width)", "(scan)"),
        (
            "(PREFERS-reduced-motion:no-preference)",
            "(scan)",
            "(width)",
        ),
    ] {
        assert_eq!(converted(prelude, true), still, "{prelude}");
        assert_eq!(converted(prelude, false), moving, "{prelude}");
    }
}

/// 엔진이 아는 기능과, Chrome도 모르는 기능이나 값은 그대로 둔다.
#[test]
fn other_conditions_are_kept() {
    for prelude in [
        "(min-width: 48rem)",
        "(400px <= width <= 700px) and (orientation: landscape)",
        "(foo: bar)",
        "(color: red)",
        "(grid: 2)",
        "(8 < color > 4)",
        "(prefers-reduced-motion: foo)",
        "(prefers-color-scheme: dark)",
    ] {
        assert_eq!(converted(prelude, false), prelude, "{prelude}");
    }
}

#[test]
fn undecided_features_are_reported_where_they_are_written() {
    let source = "p { color: red }\n@media screen and (display-mode: standalone) { }".to_owned();
    let (css, undecided) = for_engine(source.clone(), CssMediaEnvironment::MOBILE);
    assert_eq!(css, source);
    let [undecided] = &undecided[..] else {
        panic!("{undecided:?}");
    };
    assert_eq!((undecided.line, undecided.column), (1, 20));
    assert!(undecided.message.contains("display-mode: standalone"));
}
