use spinon_core::NodeId;
use spinon_layout::{
    FontStyleMode, InlineRunStyle, LayoutFrame, LigatureMode, LineBreakMode, OverflowWrapMode,
    ParagraphStyle, TextAlignMode, TextParagraphDirection, TextTransformMode, WhiteSpaceMode,
    WordBreakMode,
};
use spinon_render::RuntimeSrgbColor;
use spinon_style::{ComputedCssColor, ComputedElementStyle};

use super::super::{RuntimeLayoutFailure, layout_failure};

pub(super) fn paragraph_style(
    style: &ComputedElementStyle,
) -> Result<ParagraphStyle, RuntimeLayoutFailure> {
    let (white_space, direction) = text_flow_style(style)?;
    let (word_break, overflow_wrap) = word_wrap(style)?;
    let (line_height, line_height_is_normal) = line_height(style)?;
    let [text_indent, text_indent_percent] = text_indent(style)?;
    Ok(ParagraphStyle {
        overflow_wrap,
        writing_mode: spinon_core::WritingMode::HorizontalTb,
        text_orientation: spinon_core::TextOrientation::Mixed,
        font_family: property(style, "font-family")?.to_owned(),
        font_size: style.font_size_css_px,
        line_height,
        line_height_is_normal,
        font_weight: font_weight(style)?,
        font_style: font_style(style)?,
        white_space,
        word_break,
        hyphens: None,
        locale: None,
        direction,
        // Chrome은 `auto`에서 작은 가나와 장음 앞에서도 줄을 나눈다.
        line_break: LineBreakMode::Normal,
        ligatures: LigatureMode::Normal,
        letter_spacing: spacing(style, "letter-spacing")?,
        trailing_letter_spacing: true,
        word_spacing: spacing(style, "word-spacing")?,
        text_indent,
        text_indent_percent,
        text_indent_flags: Default::default(),
        text_transform: text_transform(style)?,
        text_align: text_align(style)?,
        max_lines: style.max_lines,
    })
}

pub(super) fn inline_run_style(
    style: &ComputedElementStyle,
) -> Result<InlineRunStyle, RuntimeLayoutFailure> {
    let (line_height, line_height_is_normal) = line_height(style)?;
    let (white_space, _) = text_flow_style(style)?;
    let (word_break, overflow_wrap) = word_wrap(style)?;
    Ok(InlineRunStyle {
        font_family: property(style, "font-family")?.to_owned(),
        font_size: style.font_size_css_px,
        line_height,
        line_height_is_normal,
        font_weight: font_weight(style)?,
        font_style: font_style(style)?,
        letter_spacing: spacing(style, "letter-spacing")?,
        word_spacing: spacing(style, "word-spacing")?,
        text_transform: text_transform(style)?,
        white_space,
        word_break,
        overflow_wrap,
    })
}

fn text_transform(style: &ComputedElementStyle) -> Result<TextTransformMode, RuntimeLayoutFailure> {
    Ok(match property(style, "text-transform")? {
        "none" => TextTransformMode::None,
        "uppercase" => TextTransformMode::Uppercase,
        "lowercase" => TextTransformMode::Lowercase,
        "capitalize" => TextTransformMode::Capitalize,
        value => return Err(unsupported_style(style.node_id, "text-transform", value)),
    })
}

fn text_flow_style(
    style: &ComputedElementStyle,
) -> Result<(WhiteSpaceMode, TextParagraphDirection), RuntimeLayoutFailure> {
    let collapse = property(style, "white-space-collapse")?;
    let wrap = property(style, "text-wrap-mode")?;
    let white_space = white_space_mode(collapse, wrap)
        .ok_or_else(|| unsupported_style(style.node_id, "white-space", "unsupported"))?;
    let direction = match property(style, "direction")? {
        "ltr" => TextParagraphDirection::Ltr,
        "rtl" => TextParagraphDirection::Rtl,
        value => return Err(unsupported_style(style.node_id, "direction", value)),
    };
    // 다른 값의 결과는 글의 언어에 따라 달라지는데 문단은 아직 언어를 받지 않는다.
    require_property(style, "line-break", &["auto"])?;
    require_property(style, "writing-mode", &["horizontal-tb"])?;
    Ok((white_space, direction))
}

/// 낱말 안에서 줄을 바꾸는 방법입니다.
fn word_wrap(
    style: &ComputedElementStyle,
) -> Result<(WordBreakMode, OverflowWrapMode), RuntimeLayoutFailure> {
    let word_break = match property(style, "word-break")? {
        "normal" => WordBreakMode::Normal,
        "break-all" => WordBreakMode::BreakAll,
        "keep-all" => WordBreakMode::KeepAll,
        value => return Err(unsupported_style(style.node_id, "word-break", value)),
    };
    let overflow_wrap = match property(style, "overflow-wrap")? {
        "normal" => OverflowWrapMode::Normal,
        "anywhere" => OverflowWrapMode::Anywhere,
        "break-word" => OverflowWrapMode::BreakWord,
        value => return Err(unsupported_style(style.node_id, "overflow-wrap", value)),
    };
    Ok((word_break, overflow_wrap))
}

/// 글자나 낱말 사이의 간격입니다. 백분율은 글자 크기를 기준으로 합니다.
fn spacing(style: &ComputedElementStyle, name: &'static str) -> Result<f32, RuntimeLayoutFailure> {
    let value = property(style, name)?;
    if value == "normal" {
        return Ok(0.0);
    }
    let [length, percent] =
        length_percentage(value).ok_or_else(|| unsupported_style(style.node_id, name, value))?;
    Ok(length + percent * style.font_size_css_px)
}

fn text_indent(style: &ComputedElementStyle) -> Result<[f32; 2], RuntimeLayoutFailure> {
    let value = property(style, "text-indent")?;
    length_percentage(value).ok_or_else(|| unsupported_style(style.node_id, "text-indent", value))
}

/// 길이와 백분율을 더한 값을 `[CSS px, 비율]`로 읽습니다. `min()` 같은 함수는 받지 않습니다.
pub(super) fn length_percentage(value: &str) -> Option<[f32; 2]> {
    let terms = match value.strip_prefix("calc(") {
        Some(sum) => sum.strip_suffix(')')?,
        None => value,
    };
    let mut total = [0.0, 0.0];
    let mut sign = 1.0;
    for term in terms.split(' ') {
        match term {
            "+" => sign = 1.0,
            "-" => sign = -1.0,
            _ => match term.strip_suffix('%') {
                Some(percent) => total[1] += sign * percent.parse::<f32>().ok()? / 100.0,
                None => total[0] += sign * parse_css_px(term)?,
            },
        }
    }
    total.iter().all(|part| part.is_finite()).then_some(total)
}

fn text_align(style: &ComputedElementStyle) -> Result<TextAlignMode, RuntimeLayoutFailure> {
    Ok(match property(style, "text-align")? {
        "start" => TextAlignMode::Start,
        "end" => TextAlignMode::End,
        "left" => TextAlignMode::Left,
        "right" => TextAlignMode::Right,
        "center" => TextAlignMode::Center,
        "justify" => TextAlignMode::Justify,
        value => return Err(unsupported_style(style.node_id, "text-align", value)),
    })
}

fn white_space_mode(collapse: &str, wrap: &str) -> Option<WhiteSpaceMode> {
    match (collapse, wrap) {
        ("collapse", "wrap") => Some(WhiteSpaceMode::Normal),
        ("collapse", "nowrap") => Some(WhiteSpaceMode::NoWrap),
        ("preserve", "nowrap") => Some(WhiteSpaceMode::Pre),
        ("preserve-breaks", "wrap") => Some(WhiteSpaceMode::PreLine),
        ("preserve", "wrap") => Some(WhiteSpaceMode::PreWrap),
        ("break-spaces", "wrap") => Some(WhiteSpaceMode::BreakSpaces),
        _ => None,
    }
}

fn font_weight(style: &ComputedElementStyle) -> Result<f32, RuntimeLayoutFailure> {
    let value = property(style, "font-weight")?;
    let weight = value
        .parse::<f32>()
        .ok()
        .filter(|weight| weight.is_finite() && (1.0..=1000.0).contains(weight))
        .ok_or_else(|| unsupported_style(style.node_id, "font-weight", value))?;
    Ok(weight)
}

fn font_style(style: &ComputedElementStyle) -> Result<FontStyleMode, RuntimeLayoutFailure> {
    let value = property(style, "font-style")?;
    match value {
        "normal" => Ok(FontStyleMode::Normal),
        "italic" => Ok(FontStyleMode::Italic),
        "oblique" => Ok(FontStyleMode::Oblique(14.0)),
        value if value.starts_with("oblique ") => {
            let angle = value
                .trim_start_matches("oblique ")
                .strip_suffix("deg")
                .and_then(|degrees| degrees.trim().parse::<f32>().ok())
                .filter(|angle| angle.is_finite() && (-90.0..=90.0).contains(angle))
                .ok_or_else(|| unsupported_style(style.node_id, "font-style", value))?;
            Ok(FontStyleMode::Oblique(angle))
        }
        value => Err(unsupported_style(style.node_id, "font-style", value)),
    }
}

fn line_height(style: &ComputedElementStyle) -> Result<(f32, bool), RuntimeLayoutFailure> {
    let value = property(style, "line-height")?;
    if value == "normal" {
        return Ok((0.0, true));
    }
    let line_height = parse_css_px(value)
        .filter(|line_height| line_height.is_finite() && *line_height >= 0.0)
        .ok_or_else(|| unsupported_style(style.node_id, "line-height", value))?;
    Ok((line_height, false))
}

pub(super) fn runtime_text_color(
    style: &ComputedElementStyle,
) -> Result<RuntimeSrgbColor, RuntimeLayoutFailure> {
    let color = style.text_fill_color.or(style.computed_color);
    let color = color.ok_or_else(|| {
        layout_failure(
            "missing_root_html_default_render_color",
            Some(style.node_id.get()),
            Some("color".to_owned()),
        )
    })?;
    srgb_color(style.node_id, color)
}

/// 화면에 칠하는 sRGB 색으로 바꿉니다.
pub(super) fn srgb_color(
    node: NodeId,
    color: ComputedCssColor,
) -> Result<RuntimeSrgbColor, RuntimeLayoutFailure> {
    let [red, green, blue, alpha] = color.displayed_srgb();
    RuntimeSrgbColor::new(red, green, blue, alpha).map_err(|error| {
        layout_failure(
            "root_html_default_render_color_invalid",
            Some(node.get()),
            Some(error.to_string()),
        )
    })
}

pub(super) fn property<'a>(
    style: &'a ComputedElementStyle,
    name: &'static str,
) -> Result<&'a str, RuntimeLayoutFailure> {
    style
        .properties
        .get(name)
        .map(String::as_str)
        .ok_or_else(|| {
            layout_failure(
                "missing_root_html_default_render_property",
                Some(style.node_id.get()),
                Some(name.to_owned()),
            )
        })
}

pub(super) fn require_property(
    style: &ComputedElementStyle,
    name: &'static str,
    allowed: &[&str],
) -> Result<(), RuntimeLayoutFailure> {
    let value = property(style, name)?;
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(unsupported_style(style.node_id, name, value))
    }
}

fn parse_css_px(value: &str) -> Option<f32> {
    value
        .strip_suffix("px")
        .and_then(|value| value.trim().parse::<f32>().ok())
        .or_else(|| (value == "0").then_some(0.0))
}

pub(super) fn unsupported_style(
    node: NodeId,
    property: &'static str,
    value: &str,
) -> RuntimeLayoutFailure {
    layout_failure(
        "unsupported_root_html_default_render_style",
        Some(node.get()),
        Some(format!("{property}: {value}")),
    )
}

pub(super) fn validate_frame(frame: LayoutFrame, node: NodeId) -> Result<(), RuntimeLayoutFailure> {
    if [frame.x, frame.y, frame.width, frame.height]
        .into_iter()
        .all(f32::is_finite)
        && frame.width >= 0.0
        && frame.height >= 0.0
    {
        Ok(())
    } else {
        Err(layout_failure(
            "root_html_default_render_frame_invalid",
            Some(node.get()),
            None,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::white_space_mode;
    use spinon_layout::WhiteSpaceMode;

    #[test]
    fn root_html_maps_pre_to_preserved_no_wrap_without_aliasing_neighbor_modes() {
        assert_eq!(
            white_space_mode("preserve", "nowrap"),
            Some(WhiteSpaceMode::Pre)
        );
        assert_eq!(
            white_space_mode("preserve", "wrap"),
            Some(WhiteSpaceMode::PreWrap)
        );
        assert_eq!(
            white_space_mode("collapse", "nowrap"),
            Some(WhiteSpaceMode::NoWrap)
        );
    }
}
