use super::{CssPageColorSchemes, blended};
use crate::{ComputedBackgroundPaint, ComputedSrgbColor, CssColorScheme, OpaqueCssSrgb};

#[test]
fn color_scheme_tokens_are_case_insensitive_and_only_can_be_at_either_end() {
    for (content, expected) in [
        ("ONLY Dark", CssPageColorSchemes::Dark),
        ("light only", CssPageColorSchemes::Light),
        ("only dark light", CssPageColorSchemes::LightAndDark),
        ("dark sepia", CssPageColorSchemes::Dark),
        ("sepia", CssPageColorSchemes::Light),
    ] {
        assert_eq!(
            CssPageColorSchemes::parse(content),
            Some(expected),
            "{content}"
        );
    }
    for content in [
        "",
        "only",
        "normal",
        "light normal",
        "light only dark",
        "only light only",
        "dark, light",
    ] {
        assert_eq!(CssPageColorSchemes::parse(content), None, "{content}");
    }
}

#[test]
fn partial_alpha_is_blended_over_the_scheme_color() {
    let partial = ComputedBackgroundPaint::Translucent(ComputedSrgbColor {
        red: 0.5,
        green: 0.25,
        blue: 0.125,
        alpha: 0.5,
    });
    let opaque = ComputedBackgroundPaint::Opaque(OpaqueCssSrgb {
        red: 18,
        green: 52,
        blue: 86,
    });
    let transparent = ComputedBackgroundPaint::Transparent;
    let (light, dark) = (CssColorScheme::Light, CssColorScheme::Dark);
    for (background, scheme, expected) in [
        (opaque, dark, [18, 52, 86, 255]),
        (partial, light, [191, 159, 143, 255]),
        (partial, dark, [73, 41, 25, 255]),
        (transparent, light, [255, 255, 255, 255]),
        (transparent, dark, [18, 18, 18, 255]),
    ] {
        assert_eq!(blended(background, scheme), expected);
    }
}
