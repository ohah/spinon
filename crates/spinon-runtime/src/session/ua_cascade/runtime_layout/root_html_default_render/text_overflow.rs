//! 상자의 너비를 넘은 줄을 `text-overflow:ellipsis`로, 줄 수를 넘은 글을 `-webkit-line-clamp`로 줄입니다.

use std::collections::{BTreeMap, BTreeSet};

use spinon_core::{HostDocumentSnapshot, HostNodeHandle, NodeId};
use spinon_layout::{
    LayoutTextSnapshot, LineEndings, ParagraphStyle, TextLayoutEngine, TextLayoutSnapshot,
    WhiteSpaceMode,
};
use spinon_style::{ComputedBlockKind, ComputedCssOverflow, ComputedElementStyle};

use super::{RuntimeLayoutFailure, inline_paint::GlyphPlace, markers, property, unsupported_style};

const ELLIPSIS: &str = "…";

/// 요소에 직접 놓인 줄의 끝에 놓을 글입니다.
#[derive(Clone, Default)]
pub(super) struct Endings<Line> {
    /// 상자의 너비를 넘은 줄에 놓는다.
    overflowing: Option<Line>,
    /// 줄 수를 정한 상자에서 마지막으로 보이는 줄에 놓는다. 뒤에 줄이 더 있을 때만 쓴다.
    last_counted: Option<Line>,
}

/// 줄의 끝에 놓을 글이 하나라도 있으면 돌려줍니다.
pub(super) fn endings(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    root_style: &ComputedElementStyle,
    style: &ComputedElementStyle,
) -> Result<Option<Endings<String>>, RuntimeLayoutFailure> {
    let endings = Endings {
        overflowing: overflow_ending(snapshot, root, root_style, style)?,
        last_counted: style.max_lines.map(|_| ELLIPSIS.to_owned()),
    };
    if style.block_kind == ComputedBlockKind::WebkitBox {
        // Chrome은 글을 이름 없는 자식에 담으므로 `text-overflow`의 효과가 없다.
        return Ok(None);
    }
    let has_any = endings.overflowing.is_some() || endings.last_counted.is_some();
    Ok(has_any.then_some(endings))
}

/// `text-overflow`가 정한 글입니다. 넘친 내용을 자르는 블록에서만 효과가 있습니다.
fn overflow_ending(
    snapshot: &HostDocumentSnapshot,
    root: HostNodeHandle,
    root_style: &ComputedElementStyle,
    style: &ComputedElementStyle,
) -> Result<Option<String>, RuntimeLayoutFailure> {
    let ending = match property(style, "text-overflow")? {
        "clip" => return Ok(None),
        "ellipsis" => ELLIPSIS.to_owned(),
        value => {
            quoted(value).ok_or_else(|| unsupported_style(style.node_id, "text-overflow", value))?
        }
    };
    let clips = [style.layout_overflow_x, style.layout_overflow_y]
        .iter()
        .any(|overflow| *overflow != Some(ComputedCssOverflow::Visible));
    let node = style.node_id;
    let clips = clips
        && !spinon_style_to_layout::overflow_applies_to_viewport(snapshot, root, root_style, node);
    Ok(clips.then_some(ending))
}

/// 계산한 값에서 따옴표로 묶은 글 하나를 읽습니다. 값이 둘이면 `None`입니다.
fn quoted(value: &str) -> Option<String> {
    let mut rest = value.strip_prefix('"')?.chars().peekable();
    let mut text = String::new();
    loop {
        match rest.next()? {
            '"' => return rest.next().is_none().then_some(text),
            '\\' => {
                let mut code = String::new();
                while let Some(digit) = rest.next_if(char::is_ascii_hexdigit) {
                    code.push(digit);
                }
                if code.is_empty() {
                    text.push(rest.next()?);
                } else {
                    // 제어 문자는 16진수와 공백 하나로 적혀 있다.
                    rest.next_if_eq(&' ');
                    text.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?);
                }
            }
            character => text.push(character),
        }
    }
}

/// 요소마다 줄의 끝에 놓을 글을 그 요소의 글꼴로 조판합니다. 글꼴에 `…`가 없으면 마침표 셋을 씁니다.
pub(super) fn layout(
    endings: &BTreeMap<NodeId, Endings<String>>,
    paragraph_styles: &BTreeMap<NodeId, ParagraphStyle>,
    engine: &mut TextLayoutEngine,
) -> Result<BTreeMap<NodeId, Endings<TextLayoutSnapshot>>, RuntimeLayoutFailure> {
    let mut result = BTreeMap::new();
    for (&node, endings) in endings {
        let Some(paragraph) = paragraph_styles.get(&node) else {
            continue;
        };
        let style = ParagraphStyle {
            letter_spacing: 0.0,
            word_spacing: 0.0,
            ..paragraph.clone()
        };
        let mut line = |ending: &Option<String>| {
            let Some(ending) = ending else {
                return Ok(None);
            };
            let mut line = |text: &str| markers::layout_line(node, text, &style, engine);
            let mut laid_out = line(ending);
            if laid_out.is_err() && ending == ELLIPSIS {
                laid_out = line("...");
            }
            laid_out.map(Some)
        };
        let laid_out = Endings {
            overflowing: line(&endings.overflowing)?,
            last_counted: line(&endings.last_counted)?,
        };
        result.insert(node, laid_out);
    }
    Ok(result)
}

/// 줄을 줄인 문단입니다.
pub(super) struct Shortened {
    pub(super) text: LayoutTextSnapshot,
    pub(super) hidden_glyphs: BTreeSet<GlyphPlace>,
    pub(super) hidden_boxes: BTreeSet<NodeId>,
}

pub(super) fn shorten(
    text: &LayoutTextSnapshot,
    endings: &Endings<TextLayoutSnapshot>,
) -> Shortened {
    let mut text = text.clone();
    let wraps = !matches!(
        text.input.style.white_space,
        WhiteSpaceMode::NoWrap | WhiteSpaceMode::Pre | WhiteSpaceMode::PreWithTabSize(_)
    );
    let endings = LineEndings {
        overflowing: endings.overflowing.as_ref(),
        last_counted: endings.last_counted.as_ref(),
    };
    let hidden = text.layout.truncate_lines(endings, wraps);
    Shortened {
        text,
        hidden_glyphs: hidden.glyphs,
        hidden_boxes: hidden.boxes,
    }
}

#[cfg(test)]
mod tests {
    use super::quoted;

    #[test]
    fn quoted_text_is_read_back_from_its_computed_value() {
        for (value, text) in [
            (r#""""#, Some("")),
            (r#"" - ""#, Some(" - ")),
            (r#""\"\\""#, Some("\"\\")),
            (r#""a\9 b""#, Some("a\tb")),
            (r#""-" ellipsis"#, None),
            ("ellipsis clip", None),
            (r#""-"#, None),
        ] {
            assert_eq!(quoted(value).as_deref(), text, "{value}");
        }
    }
}
