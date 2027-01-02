use spinon_core::{NodeId, StyleRevision};
use style::properties::{ComputedValues, LonghandId, PropertyDeclarationId};
use style::values::specified::border::BorderStyle;
use style::values::specified::outline::OutlineStyle;
use style_traits::ToCss;

use crate::{
    ComputedBackgroundPaint, ComputedBorderPaint, ComputedBorderStyle, ComputedCssColor,
    ComputedSrgbColor, CssOrigin, OpaqueCssSrgb, StylesheetSource,
};

use super::{
    ComputedStyleProfile, CssCascadeError, CssPageColorSchemes, CssViewport, StyloDocumentView,
    compute_cascade,
    incremental::used_width,
    runtime_layout::{
        RUNTIME_FLEX_LAYOUT_AUTHOR_PROPERTIES, RUNTIME_FLEX_LAYOUT_PROPERTIES,
        runtime_flex_wrap_properties,
    },
};

pub(super) const RUNTIME_BLOCK_PAINT_AUTHOR_PROPERTIES: &[&str] = &[
    "display",
    "position",
    "inset",
    "top",
    "right",
    "bottom",
    "left",
    "box-sizing",
    "width",
    "height",
    "background-color",
    "color",
    "font-size",
    "font-family",
];

pub(super) const RUNTIME_ROOT_HTML_BLOCK_PAINT_AUTHOR_PROPERTIES: &[&str] = &[
    "display",
    "box-sizing",
    "width",
    "height",
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "background-color",
    "color-scheme",
];

pub(super) const RUNTIME_ROOT_HTML_TEXT_PAINT_AUTHOR_PROPERTIES: &[&str] = &[
    "container-type",
    "container-name",
    "object-fit",
    "object-position",
    "image-rendering",
    "display",
    "flex",
    "flex-flow",
    "flex-direction",
    "flex-wrap",
    "flex-grow",
    "flex-shrink",
    "flex-basis",
    "order",
    "box-sizing",
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "aspect-ratio",
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "border",
    "border-width",
    "border-style",
    "border-color",
    "border-top-color",
    "border-right-color",
    "border-bottom-color",
    "border-left-color",
    "border-top-width",
    "border-right-width",
    "border-bottom-width",
    "border-left-width",
    "border-top-style",
    "border-right-style",
    "border-bottom-style",
    "border-left-style",
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-right-radius",
    "border-bottom-left-radius",
    "border-start-start-radius",
    "border-start-end-radius",
    "border-end-end-radius",
    "border-end-start-radius",
    "box-shadow",
    "background-attachment",
    "background-clip",
    "background-image",
    "background-origin",
    "background-position-x",
    "background-position-y",
    "background-repeat",
    "background-size",
    "outline",
    "outline-color",
    "outline-offset",
    "outline-style",
    "outline-width",
    "list-style",
    "list-style-type",
    "list-style-position",
    "list-style-image",
    "background-color",
    "color",
    "color-scheme",
    "visibility",
    "position",
    "top",
    "right",
    "bottom",
    "left",
    "z-index",
    "cursor",
    "isolation",
    "pointer-events",
    "opacity",
    "clip-path",
    "filter",
    "transform",
    "transform-origin",
    "translate",
    "rotate",
    "scale",
    "will-change",
    "transition-behavior",
    "transition-delay",
    "transition-duration",
    "transition-property",
    "transition-timing-function",
    "font-family",
    "font-size",
    "font-weight",
    "font-style",
    "line-height",
    "white-space",
    "white-space-collapse",
    "text-wrap-mode",
    "word-break",
    "overflow-wrap",
    "letter-spacing",
    "word-spacing",
    "text-indent",
    "text-transform",
    "text-align",
    "text-overflow",
    "vertical-align",
    "alignment-baseline",
    "baseline-shift",
    "baseline-source",
    "text-decoration",
    "text-decoration-line",
    "text-decoration-style",
    "text-decoration-color",
    "text-decoration-thickness",
    "direction",
    "writing-mode",
    "grid-template-columns",
    "grid-template-rows",
    "grid-template-areas",
    "align-content",
    "justify-content",
    "grid-auto-flow",
    "grid-auto-rows",
    "grid-auto-columns",
    "grid-row-start",
    "grid-row-end",
    "grid-column-start",
    "grid-column-end",
    "grid-row",
    "grid-column",
    "grid-area",
    "align-items",
    "align-self",
    "justify-items",
    "justify-self",
    "place-items",
    "gap",
    "row-gap",
    "column-gap",
    "overflow",
    "overflow-x",
    "overflow-y",
];

const ROOT_HTML_BLOCK_PAINT_UA_STYLESHEET: &str =
    include_str!("../../../resources/ua/root-html-v0.css");

pub(super) const RUNTIME_BLOCK_IMAGE_AUTHOR_PROPERTIES: &[&str] = &[
    "display",
    "position",
    "inset",
    "top",
    "right",
    "bottom",
    "left",
    "box-sizing",
    "width",
    "height",
    "background-color",
    "color",
    "font-size",
    "font-family",
    "object-fit",
    "object-position",
    "image-rendering",
];

pub(super) const RUNTIME_BLOCK_FORMATTING_AUTHOR_PROPERTIES: &[&str] = &[
    "display",
    "position",
    "inset",
    "top",
    "right",
    "bottom",
    "left",
    "box-sizing",
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "border",
    "border-width",
    "border-top-width",
    "border-right-width",
    "border-bottom-width",
    "border-left-width",
    "border-style",
    "border-top-style",
    "border-right-style",
    "border-bottom-style",
    "border-left-style",
    "border-color",
    "border-top-color",
    "border-right-color",
    "border-bottom-color",
    "border-left-color",
    "background-color",
    "color",
    "font-size",
    "font-family",
];

pub(super) const RUNTIME_BLOCK_POSITIONING_AUTHOR_PROPERTIES: &[&str] = &[
    "display",
    "position",
    "inset",
    "top",
    "right",
    "bottom",
    "left",
    "direction",
    "box-sizing",
    "width",
    "height",
    "min-width",
    "max-width",
    "min-height",
    "max-height",
    "aspect-ratio",
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "border",
    "border-width",
    "border-top-width",
    "border-right-width",
    "border-bottom-width",
    "border-left-width",
    "border-style",
    "border-top-style",
    "border-right-style",
    "border-bottom-style",
    "border-left-style",
    "border-color",
    "border-top-color",
    "border-right-color",
    "border-bottom-color",
    "border-left-color",
    "background-color",
    "color",
    "font-size",
    "font-family",
];

pub(super) fn runtime_block_paint_properties() -> Vec<(&'static str, LonghandId)> {
    let mut properties = runtime_block_layout_properties();
    properties.extend([
        ("background-color", LonghandId::BackgroundColor),
        ("color", LonghandId::Color),
        ("font-family", LonghandId::FontFamily),
    ]);
    properties
}

pub(super) fn c19_computed_color_properties() -> Vec<(&'static str, LonghandId)> {
    vec![
        ("background-color", LonghandId::BackgroundColor),
        ("color", LonghandId::Color),
    ]
}

pub(super) fn runtime_root_html_block_paint_properties() -> Vec<(&'static str, LonghandId)> {
    let mut properties = runtime_block_paint_properties();
    properties.push(("color-scheme", LonghandId::ColorScheme));
    properties
}

pub(super) fn runtime_root_html_text_paint_properties() -> Vec<(&'static str, LonghandId)> {
    let mut properties = runtime_root_html_block_paint_properties();
    properties.extend([
        ("object-fit", LonghandId::ObjectFit),
        ("object-position", LonghandId::ObjectPosition),
        ("image-rendering", LonghandId::ImageRendering),
        ("flex-wrap", LonghandId::FlexWrap),
        ("min-width", LonghandId::MinWidth),
        ("max-width", LonghandId::MaxWidth),
        ("min-height", LonghandId::MinHeight),
        ("max-height", LonghandId::MaxHeight),
        ("aspect-ratio", LonghandId::AspectRatio),
        ("padding-top", LonghandId::PaddingTop),
        ("padding-right", LonghandId::PaddingRight),
        ("padding-bottom", LonghandId::PaddingBottom),
        ("padding-left", LonghandId::PaddingLeft),
        ("border-top-width", LonghandId::BorderTopWidth),
        ("border-right-width", LonghandId::BorderRightWidth),
        ("border-bottom-width", LonghandId::BorderBottomWidth),
        ("border-left-width", LonghandId::BorderLeftWidth),
        ("border-top-style", LonghandId::BorderTopStyle),
        ("border-right-style", LonghandId::BorderRightStyle),
        ("border-bottom-style", LonghandId::BorderBottomStyle),
        ("border-left-style", LonghandId::BorderLeftStyle),
        ("font-size", LonghandId::FontSize),
        ("font-weight", LonghandId::FontWeight),
        ("font-style", LonghandId::FontStyle),
        ("line-height", LonghandId::LineHeight),
        ("white-space-collapse", LonghandId::WhiteSpaceCollapse),
        ("text-wrap-mode", LonghandId::TextWrapMode),
        ("word-break", LonghandId::WordBreak),
        ("overflow-wrap", LonghandId::OverflowWrap),
        ("letter-spacing", LonghandId::LetterSpacing),
        ("word-spacing", LonghandId::WordSpacing),
        ("text-indent", LonghandId::TextIndent),
        ("text-transform", LonghandId::TextTransform),
        ("text-align", LonghandId::TextAlign),
        ("text-overflow", LonghandId::TextOverflow),
        ("text-decoration-line", LonghandId::TextDecorationLine),
        ("text-decoration-style", LonghandId::TextDecorationStyle),
        (
            "text-decoration-thickness",
            LonghandId::TextDecorationThickness,
        ),
        ("line-break", LonghandId::LineBreak),
        ("direction", LonghandId::Direction),
        ("writing-mode", LonghandId::WritingMode),
        ("overflow-x", LonghandId::OverflowX),
        ("overflow-y", LonghandId::OverflowY),
        ("visibility", LonghandId::Visibility),
        ("z-index", LonghandId::ZIndex),
        ("cursor", LonghandId::Cursor),
        ("isolation", LonghandId::Isolation),
        ("pointer-events", LonghandId::PointerEvents),
        ("opacity", LonghandId::Opacity),
        ("grid-template-columns", LonghandId::GridTemplateColumns),
        ("grid-template-rows", LonghandId::GridTemplateRows),
        ("grid-template-areas", LonghandId::GridTemplateAreas),
        ("align-content", LonghandId::AlignContent),
        ("align-self", LonghandId::AlignSelf),
        ("justify-content", LonghandId::JustifyContent),
        ("justify-items", LonghandId::JustifyItems),
        ("justify-self", LonghandId::JustifySelf),
        ("row-gap", LonghandId::RowGap),
        ("column-gap", LonghandId::ColumnGap),
        ("grid-auto-flow", LonghandId::GridAutoFlow),
        ("grid-auto-rows", LonghandId::GridAutoRows),
        ("grid-auto-columns", LonghandId::GridAutoColumns),
        ("grid-row-start", LonghandId::GridRowStart),
        ("grid-row-end", LonghandId::GridRowEnd),
        ("grid-column-start", LonghandId::GridColumnStart),
        ("grid-column-end", LonghandId::GridColumnEnd),
    ]);
    properties.sort_by_key(|(name, _)| *name);
    properties.dedup_by_key(|(name, _)| *name);
    properties
}

pub(super) fn runtime_block_image_properties() -> Vec<(&'static str, LonghandId)> {
    let mut properties = runtime_block_paint_properties();
    properties.extend([
        ("object-fit", LonghandId::ObjectFit),
        ("object-position", LonghandId::ObjectPosition),
        ("image-rendering", LonghandId::ImageRendering),
    ]);
    properties
}

pub(super) fn runtime_block_formatting_properties() -> Vec<(&'static str, LonghandId)> {
    let mut properties = runtime_block_layout_properties();
    properties.extend([
        ("background-color", LonghandId::BackgroundColor),
        ("color", LonghandId::Color),
        ("font-family", LonghandId::FontFamily),
    ]);
    properties
}

pub(super) fn runtime_block_positioning_properties() -> Vec<(&'static str, LonghandId)> {
    runtime_block_formatting_properties()
}

fn runtime_block_layout_properties() -> Vec<(&'static str, LonghandId)> {
    RUNTIME_FLEX_LAYOUT_PROPERTIES
        .iter()
        .copied()
        .filter(|(name, _)| *name != "flex-wrap")
        .collect()
}

#[derive(Default)]
pub(super) struct ProfileBackground {
    pub opaque: Option<OpaqueCssSrgb>,
    pub paint: Option<ComputedBackgroundPaint>,
    pub computed: Option<ComputedCssColor>,
}

pub(super) fn computed_background_for_profile(
    profile: ComputedStyleProfile,
    computed: &ComputedValues,
    node: NodeId,
) -> Result<ProfileBackground, CssCascadeError> {
    match profile {
        ComputedStyleProfile::S04FlexPaintV1 => {
            let color = super::s04::computed_background_color(computed, node)?;
            Ok(ProfileBackground {
                opaque: Some(color),
                paint: Some(ComputedBackgroundPaint::Opaque(color)),
                computed: None,
            })
        }
        ComputedStyleProfile::RuntimeFlexPaintV1
        | ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1
        | ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1
        | ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1
        | ComputedStyleProfile::RuntimeBlockPaintV1
        | ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1
        | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
        | ComputedStyleProfile::RuntimeBlockImageV1
        | ComputedStyleProfile::RuntimeBlockFormattingV1
        | ComputedStyleProfile::RuntimeBlockPositioningV1
        | ComputedStyleProfile::RuntimeBlockFlexStackingV1
        | ComputedStyleProfile::RuntimeBlockFlexOverflowClipV1
        | ComputedStyleProfile::C19BoxPaintOpacityV1
        | ComputedStyleProfile::RuntimeBlockFlexScrollGestureV1
        | ComputedStyleProfile::RuntimeBlockFlexGridV1
        | ComputedStyleProfile::RuntimeBlockFlexGridPlacementV1
        | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementV1
        | ComputedStyleProfile::RuntimeBlockFlexGridAutoPlacementDenseV1
        | ComputedStyleProfile::RuntimeBlockFlexGridTemplateV1
        | ComputedStyleProfile::RuntimeBlockFlexGridTrackSizingV1 => {
            let mut resolved = None;
            let paint = match profile {
                ComputedStyleProfile::C19BoxPaintOpacityV1 => {
                    computed_c19_runtime_background_paint(computed, node)?
                }
                ComputedStyleProfile::RuntimeFlexCustomPropertiesMediaEnvironmentV1 => {
                    computed_displayed_background_paint(computed, node)?
                }
                ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1 => {
                    computed_root_html_block_background_paint(computed, node)?
                }
                ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 => {
                    // 그릴 때 생략하는 완전 투명 배경도 CSSOM에는 색 채널이 남는다.
                    let color = computed.resolve_color(&computed.clone_background_color());
                    let value = ComputedCssColor::from_absolute_color(color).map_err(|reason| {
                        CssCascadeError::UnsupportedComputedBackgroundColor {
                            node,
                            reason: reason.to_owned(),
                        }
                    })?;
                    resolved = Some(value);
                    OpaqueCssSrgb::displayed_paint(value)
                }
                _ => computed_runtime_background_paint(computed, node)?,
            };
            let color = match paint {
                ComputedBackgroundPaint::Transparent => None,
                ComputedBackgroundPaint::Opaque(color) => Some(color),
                ComputedBackgroundPaint::Translucent(_) => None,
            };
            Ok(ProfileBackground {
                opaque: color,
                paint: Some(paint),
                computed: resolved,
            })
        }
        _ => Ok(ProfileBackground::default()),
    }
}

/// `-webkit-text-fill-color`의 색입니다. 읽지 못한 값은 요소를 밝혀 거부합니다.
pub(super) fn computed_text_fill_color(
    fill: Result<Option<style::color::AbsoluteColor>, String>,
    node: NodeId,
) -> Result<Option<ComputedCssColor>, CssCascadeError> {
    let property = "-webkit-text-fill-color";
    let fill = fill.map_err(|value| CssCascadeError::UnsupportedComputedProperty {
        node,
        property,
        value,
    })?;
    let color = fill.map(ComputedCssColor::from_absolute_color).transpose();
    color.map_err(|reason| CssCascadeError::UnsupportedComputedCssColor {
        node,
        property,
        reason: reason.to_owned(),
    })
}

/// 글자에 긋는 선의 색입니다. 지정하지 않으면 글자를 칠하는 색을 씁니다.
pub(super) fn computed_text_decoration_color(
    profile: ComputedStyleProfile,
    computed: &ComputedValues,
    node: NodeId,
    fill: Option<ComputedCssColor>,
) -> Result<Option<ComputedCssColor>, CssCascadeError> {
    if profile != ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        return Ok(None);
    }
    let own = computed.clone_text_decoration_color();
    if let (true, Some(fill)) = (own.is_currentcolor(), fill) {
        return Ok(Some(fill));
    }
    let color = computed.resolve_color(&own);
    let color = ComputedCssColor::from_absolute_color(color).map_err(|reason| {
        CssCascadeError::UnsupportedComputedCssColor {
            node,
            property: "text-decoration-color",
            reason: reason.to_owned(),
        }
    })?;
    Ok(Some(color))
}

pub(super) fn computed_color_for_profile(
    profile: ComputedStyleProfile,
    computed: &ComputedValues,
    node: NodeId,
) -> Result<(Option<ComputedCssColor>, Option<ComputedCssColor>), CssCascadeError> {
    if !matches!(
        profile,
        ComputedStyleProfile::C19ComputedColorV1 | ComputedStyleProfile::RuntimeRootHtmlTextPaintV1
    ) {
        return Ok((None, None));
    }

    let computed_color =
        ComputedCssColor::from_absolute_color(computed.clone_color()).map_err(|reason| {
            CssCascadeError::UnsupportedComputedCssColor {
                node,
                property: "color",
                reason: reason.to_owned(),
            }
        })?;
    if profile == ComputedStyleProfile::RuntimeRootHtmlTextPaintV1 {
        return Ok((Some(computed_color), None));
    }

    let background = match computed.clone_background_color() {
        style::values::computed::Color::Absolute(color) => color,
        style::values::computed::Color::CurrentColor => computed.clone_color(),
        _ => {
            return Err(CssCascadeError::UnsupportedComputedCssColor {
                node,
                property: "background-color",
                reason: "Stylo computed color가 절대 색상 또는 currentColor가 아닙니다".to_owned(),
            });
        }
    };
    let computed_background_color =
        ComputedCssColor::from_absolute_color(background).map_err(|reason| {
            CssCascadeError::UnsupportedComputedCssColor {
                node,
                property: "background-color",
                reason: reason.to_owned(),
            }
        })?;
    Ok((Some(computed_color), Some(computed_background_color)))
}

/// C08의 제한 Block 입력과 background paint를 같은 Stylo cascade에서 계산합니다.
pub fn compute_runtime_block_paint_cascade(
    view: &StyloDocumentView,
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    compute_runtime_block_paint_cascade_with_stylesheets(view, &[], viewport, style_revision)
}

/// C08의 제한 author stylesheet와 inline 입력을 같은 Stylo cascade에서 계산합니다.
pub fn compute_runtime_block_paint_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let properties = runtime_block_paint_properties();
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        ComputedStyleProfile::RuntimeBlockPaintV1,
    )
}

/// C04.12의 parsed root HTML document를 제한 Block paint profile로 계산합니다.
pub fn compute_runtime_root_html_block_paint_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let properties = runtime_root_html_block_paint_properties();
    let user_agent_stylesheets = [StylesheetSource {
        id: "ua:root-html-block-paint-v0".to_owned(),
        base_url: "https://spinon.invalid/ua/root-html-block-paint-v0.css".to_owned(),
        origin: CssOrigin::UserAgent,
        css: ROOT_HTML_BLOCK_PAINT_UA_STYLESHEET.to_owned(),
    }];
    super::compute_cascade_with_additional_user_agent_stylesheets(
        view,
        &user_agent_stylesheets,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        ComputedStyleProfile::RuntimeRootHtmlBlockPaintV1,
    )
}

/// C04.12의 parsed root HTML 고정 direct-text paint computed values를 계산합니다.
pub fn compute_runtime_root_html_text_paint_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    root_html_text_paint_cascade(view, author_stylesheets, viewport, style_revision, None)
}

/// 직전 화면에서 이어지는 전환을 `time`초의 값으로 계산합니다.
///
/// 함께 돌려주는 [`StyleTransitions`]는 이 화면을 내보낸 뒤 다음 계산의 `previous`가 됩니다. 내보내지 않았으면 버리고
/// 이전 것을 다시 넘깁니다. `time`은 `previous`의 시각보다 앞설 수 없어 그보다 작으면 그 시각으로 계산합니다.
pub fn compute_runtime_root_html_text_paint_cascade_with_transitions(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
    previous: &super::StyleTransitions,
    time: f64,
) -> Result<(super::ComputedStyleSnapshot, super::StyleTransitions), CssCascadeError> {
    let mut next = super::StyleTransitions::default();
    let time = time.max(previous.time());
    let update = super::transitions::TransitionUpdate::new(previous, &mut next, time);
    let styles = root_html_text_paint_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        Some(update),
    )?;
    super::transitions::TransitionUpdate::finish(previous, &mut next);
    Ok((styles, next))
}

fn root_html_text_paint_cascade(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
    transitions: Option<super::transitions::TransitionUpdate<'_>>,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let properties = runtime_root_html_text_paint_properties();
    // 스타일 엔진은 `color-scheme:normal`을 OS의 설정으로 풀어서 바탕은 희고 글자도 흰 페이지가
    // 생길 수 있다. 문서가 받는 화면을 뿌리에 적어 바탕과 글자가 같은 화면을 따르게 한다.
    let schemes = match viewport.media_environment.page_color_schemes {
        CssPageColorSchemes::Light => "light",
        CssPageColorSchemes::Dark => "dark",
        CssPageColorSchemes::LightAndDark => "light dark",
    };
    let page_rule = format!(":root {{ color-scheme: {schemes}; color: light-dark(#000, #fff); }}");
    // 이 화면에서만 읽을 수 있는 속성이다.
    let button_rule = "button { appearance: auto; }";
    let user_agent_stylesheets = [StylesheetSource {
        id: "ua:root-html-text-paint-v0".to_owned(),
        base_url: "https://spinon.invalid/ua/root-html-text-paint-v0.css".to_owned(),
        origin: CssOrigin::UserAgent,
        css: format!("{ROOT_HTML_BLOCK_PAINT_UA_STYLESHEET}\n{page_rule}\n{button_rule}"),
    }];
    super::compute_cascade_with_options(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        ComputedStyleProfile::RuntimeRootHtmlTextPaintV1,
        super::CascadeOptions {
            additional_user_agent_stylesheets: &user_agent_stylesheets,
            author_properties_override: None,
            allow_visibility_collapse: false,
            transitions,
        },
    )
}

/// C19.1의 `color`와 `background-color`를 Stylo typed carrier로 계산합니다.
pub fn compute_c19_computed_color_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let properties = c19_computed_color_properties();
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        ComputedStyleProfile::C19ComputedColorV1,
    )
}

/// C18.3의 image object properties와 Block paint를 같은 cascade에서 계산합니다.
pub fn compute_runtime_block_image_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let properties = runtime_block_image_properties();
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        ComputedStyleProfile::RuntimeBlockImageV1,
    )
}

/// C09.1의 Block 흐름·상자 속성과 기본 paint를 같은 Stylo cascade에서 계산합니다.
pub fn compute_runtime_block_formatting_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let properties = runtime_block_formatting_properties();
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        ComputedStyleProfile::RuntimeBlockFormattingV1,
    )
}

/// C12.2의 Block absolute positioning과 기존 Block 입력·기본 paint를 계산합니다.
pub fn compute_runtime_block_positioning_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let properties = runtime_block_positioning_properties();
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        ComputedStyleProfile::RuntimeBlockPositioningV1,
    )
}

/// C04.10 runtime Flex와 단색 배경 paint를 같은 Stylo cascade에서 계산합니다.
pub fn compute_runtime_flex_paint_cascade(
    view: &StyloDocumentView,
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let mut properties = super::runtime_layout::runtime_flex_wrap_properties();
    properties.push(("background-color", LonghandId::BackgroundColor));
    compute_cascade(
        view,
        &[],
        viewport,
        style_revision,
        &properties,
        super::ComputedStyleProfile::RuntimeFlexPaintV1,
    )
}

/// C05.1 사용자 지정 속성과 `var()`를 포함하는 runtime layout·paint snapshot을 계산합니다.
pub fn compute_runtime_flex_custom_properties_paint_cascade(
    view: &StyloDocumentView,
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    compute_runtime_flex_custom_properties_paint_cascade_with_stylesheets(
        view,
        &[],
        viewport,
        style_revision,
    )
}

/// C04.11 author stylesheet와 C05.1 사용자 지정 속성을 runtime layout·paint에서 계산합니다.
pub fn compute_runtime_flex_custom_properties_paint_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let mut properties = runtime_flex_wrap_properties();
    properties.push(("background-color", LonghandId::BackgroundColor));
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        super::ComputedStyleProfile::RuntimeFlexCustomPropertiesPaintV1,
    )
}

/// C05.2 stylesheet `@property` 등록을 포함하는 runtime layout·paint snapshot을 계산합니다.
pub fn compute_runtime_flex_registered_properties_paint_cascade_with_stylesheets(
    view: &StyloDocumentView,
    author_stylesheets: &[StylesheetSource],
    viewport: CssViewport,
    style_revision: StyleRevision,
) -> Result<super::ComputedStyleSnapshot, CssCascadeError> {
    let mut properties = runtime_flex_wrap_properties();
    properties.push(("background-color", LonghandId::BackgroundColor));
    compute_cascade(
        view,
        author_stylesheets,
        viewport,
        style_revision,
        &properties,
        super::ComputedStyleProfile::RuntimeFlexRegisteredPropertiesPaintV1,
    )
}

pub(super) fn computed_runtime_background_paint(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<ComputedBackgroundPaint, CssCascadeError> {
    match computed.clone_background_color() {
        style::values::computed::Color::Absolute(color) => {
            OpaqueCssSrgb::runtime_paint_from_absolute_color(color).map_err(|reason| {
                CssCascadeError::UnsupportedComputedBackgroundColor {
                    node,
                    reason: reason.to_owned(),
                }
            })
        }
        _ => Err(CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: "Stylo 계산값이 절대 색상이 아닙니다".to_owned(),
        }),
    }
}

/// 기본 HTML 화면과 페이지의 배경입니다. `currentColor`와 모든 색 공간, 반투명한 색을 받습니다.
fn computed_displayed_background_paint(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<ComputedBackgroundPaint, CssCascadeError> {
    let color = computed.resolve_color(&computed.clone_background_color());
    OpaqueCssSrgb::displayed_paint_from_absolute_color(color).map_err(|reason| {
        CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: reason.to_owned(),
        }
    })
}

fn computed_root_html_background_paint(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<ComputedBackgroundPaint, CssCascadeError> {
    let color = match computed.clone_background_color() {
        style::values::computed::Color::Absolute(color) => color,
        _ => {
            return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
                node,
                reason: "Stylo 계산값이 절대 색상이 아닙니다".to_owned(),
            });
        }
    };
    let converted = ComputedCssColor::from_absolute_color(color).map_err(|reason| {
        CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: reason.to_owned(),
        }
    })?;
    if converted.color_space != crate::ComputedCssColorSpace::Srgb {
        return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: "root HTML Canvas profile은 sRGB 색상만 지원합니다".to_owned(),
        });
    }
    let [red, green, blue, alpha] = converted.converted_srgb;
    if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) {
        return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: "root HTML Canvas alpha가 유한한 0..1 값이 아닙니다".to_owned(),
        });
    }
    if alpha == 0.0 {
        return Ok(ComputedBackgroundPaint::Transparent);
    }
    if [red, green, blue]
        .iter()
        .any(|channel| !channel.is_finite() || !(0.0..=1.0).contains(channel))
    {
        return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: "root HTML Canvas sRGB channel이 0..1 범위를 벗어났습니다".to_owned(),
        });
    }
    if alpha == 1.0 {
        let channel_byte = |value: f32| {
            let scaled = value * 255.0;
            let rounded = scaled.round();
            ((scaled - rounded).abs() <= 0.0001).then_some(rounded as u8)
        };
        let Some(red) = channel_byte(red) else {
            return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
                node,
                reason: "root HTML Canvas red channel은 8-bit 경계에 맞지 않습니다".to_owned(),
            });
        };
        let Some(green) = channel_byte(green) else {
            return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
                node,
                reason: "root HTML Canvas green channel은 8-bit 경계에 맞지 않습니다".to_owned(),
            });
        };
        let Some(blue) = channel_byte(blue) else {
            return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
                node,
                reason: "root HTML Canvas blue channel은 8-bit 경계에 맞지 않습니다".to_owned(),
            });
        };
        return Ok(ComputedBackgroundPaint::Opaque(OpaqueCssSrgb {
            red,
            green,
            blue,
        }));
    }
    Ok(ComputedBackgroundPaint::Translucent(ComputedSrgbColor {
        red,
        green,
        blue,
        alpha,
    }))
}

fn computed_root_html_block_background_paint(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<ComputedBackgroundPaint, CssCascadeError> {
    let paint = computed_root_html_background_paint(computed, node)?;
    if matches!(paint, ComputedBackgroundPaint::Translucent(_)) {
        return Err(CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: "root HTML Block paint는 부분 alpha를 지원하지 않습니다".to_owned(),
        });
    }
    Ok(paint)
}

pub(super) fn computed_c19_runtime_background_paint(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<ComputedBackgroundPaint, CssCascadeError> {
    match computed.clone_background_color() {
        style::values::computed::Color::Absolute(color) => {
            OpaqueCssSrgb::c19_runtime_paint_from_absolute_color(color).map_err(|reason| {
                CssCascadeError::UnsupportedComputedBackgroundColor {
                    node,
                    reason: reason.to_owned(),
                }
            })
        }
        _ => Err(CssCascadeError::UnsupportedComputedBackgroundColor {
            node,
            reason: "Stylo 계산값이 절대 색상이 아닙니다".to_owned(),
        }),
    }
}

pub(super) fn computed_runtime_border_paint(
    computed: &ComputedValues,
    node: NodeId,
    border: super::ComputedLayoutBorder,
) -> Result<ComputedBorderPaint, CssCascadeError> {
    computed_border_paint(
        computed,
        node,
        border,
        OpaqueCssSrgb::runtime_paint_from_absolute_color,
        |style| (style == BorderStyle::Solid).then_some(ComputedBorderStyle::Solid),
    )
}

pub(super) fn computed_c19_runtime_border_paint(
    computed: &ComputedValues,
    node: NodeId,
    border: super::ComputedLayoutBorder,
) -> Result<ComputedBorderPaint, CssCascadeError> {
    computed_border_paint(
        computed,
        node,
        border,
        OpaqueCssSrgb::c19_runtime_paint_from_absolute_color,
        |style| (style == BorderStyle::Solid).then_some(ComputedBorderStyle::Solid),
    )
}

/// 기본 HTML 상자의 둥근 모서리입니다. 네 모서리가 모두 각지면 없습니다.
pub(super) fn computed_corner_radii(
    computed: &ComputedValues,
) -> Option<crate::ComputedCornerRadii> {
    let radii = crate::ComputedCornerRadii([
        computed.clone_border_top_left_radius(),
        computed.clone_border_top_right_radius(),
        computed.clone_border_bottom_right_radius(),
        computed.clone_border_bottom_left_radius(),
    ]);
    (!radii.is_zero()).then_some(radii)
}

/// `will-change`에 적은 이름 가운데, 그 속성을 쓴 것처럼 쌓임 맥락을 만들고 고정 상자의 기준이 되는 것입니다.
const WILL_CHANGE_CONTAINERS: &[&str] = &[
    "transform",
    "translate",
    "rotate",
    "scale",
    "perspective",
    "transform-style",
    "offset-path",
    "filter",
    "backdrop-filter",
    "contain",
];

/// `will-change`에 적은 이름 가운데 쌓임 맥락만 만드는 것입니다.
const WILL_CHANGE_CONTEXTS: &[&str] = &[
    "opacity",
    "isolation",
    "position",
    "clip-path",
    "mask",
    "mask-image",
    "-webkit-mask",
    "mix-blend-mode",
    "view-transition-name",
];

fn will_change(computed: &ComputedValues, names: &[&str]) -> bool {
    let value =
        computed.computed_value_to_string(PropertyDeclarationId::Longhand(LonghandId::WillChange));
    value.split(',').any(|name| names.contains(&name.trim()))
}

/// 기본 HTML의 상자를 옮기고 돌리고 키우는 변환입니다. 자리만 잡아 둔 상자에도 있습니다.
pub(super) fn computed_transform(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<Option<crate::ComputedTransform>, CssCascadeError> {
    let names = [
        ("transform", LonghandId::Transform),
        ("translate", LonghandId::Translate),
        ("rotate", LonghandId::Rotate),
        ("scale", LonghandId::Scale),
    ];
    let value = |id| computed.computed_value_to_string(PropertyDeclarationId::Longhand(id));
    if names.iter().all(|(_, id)| value(*id) == "none")
        && !will_change(computed, WILL_CHANGE_CONTAINERS)
    {
        return Ok(None);
    }
    let origin = computed.clone_transform_origin();
    let transform = crate::ComputedTransform::new(
        &computed.clone_translate(),
        &computed.clone_rotate(),
        &computed.clone_scale(),
        &computed.clone_transform().0,
        ([origin.horizontal, origin.vertical], origin.depth),
        will_change(computed, &["transform", "rotate", "scale"]),
    );
    transform.map(Some).map_err(|property| {
        let id = names.iter().find(|(name, _)| *name == property);
        CssCascadeError::UnsupportedComputedProperty {
            node,
            property,
            value: id.map(|(_, id)| value(*id)).unwrap_or_default(),
        }
    })
}

/// `will-change:opacity`처럼 쌓임 맥락만 만드는 요소인지 여부입니다. `isolation:isolate`와 결과가 같습니다.
pub(super) fn will_change_isolates(computed: &ComputedValues) -> bool {
    will_change(computed, WILL_CHANGE_CONTEXTS)
}

/// 기본 HTML에서 `display:list-item`인 블록의 표시입니다.
pub(super) fn computed_list_item(computed: &ComputedValues) -> Option<crate::ComputedListItem> {
    use style::counter_style::CounterStyle;
    use style::values::specified::box_::{DisplayInside, DisplayOutside};

    let display = computed.clone_display();
    if !display.is_list_item()
        || display.outside() != DisplayOutside::Block
        || display.inside() != DisplayInside::Flow
    {
        return None;
    }
    let marker = match computed.clone_list_style_type().0 {
        CounterStyle::None => crate::ComputedListMarker::None,
        CounterStyle::Name(name) => crate::ComputedListMarker::Named(name.0.to_string()),
        CounterStyle::String(text) => crate::ComputedListMarker::Text(text.0.to_string()),
        CounterStyle::Symbols { .. } => crate::ComputedListMarker::Symbols,
    };
    Some(crate::ComputedListItem {
        marker,
        is_inside: computed.clone_list_style_position()
            == style::computed_values::list_style_position::T::Inside,
        has_image: !matches!(
            computed.clone_list_style_image(),
            style::values::computed::Image::None
        ),
    })
}

/// 기본 HTML 상자의 배경에 놓는 그러데이션과, 배경색을 칠하는 자리입니다.
pub(super) fn computed_backgrounds(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<crate::ComputedBackgroundLayers, CssCascadeError> {
    crate::ComputedBackgroundLayers::from_computed(computed).map_err(|(property, reason)| {
        CssCascadeError::UnsupportedComputedProperty {
            node,
            property,
            value: reason.to_owned(),
        }
    })
}

/// 기본 HTML 상자의 그림자입니다. 위에 있는 것부터 놓습니다.
pub(super) fn computed_box_shadows(
    computed: &ComputedValues,
    node: NodeId,
) -> Result<Vec<crate::ComputedBoxShadow>, CssCascadeError> {
    let shadows = &computed.get_effects().box_shadow.0;
    shadows
        .iter()
        .map(|shadow| {
            let color = computed.resolve_color(&shadow.base.color);
            let color = OpaqueCssSrgb::displayed_paint_from_absolute_color(color);
            Ok(crate::ComputedBoxShadow {
                offset: [shadow.base.horizontal.px(), shadow.base.vertical.px()],
                blur: shadow.base.blur.px(),
                spread: shadow.spread.px(),
                color: color.map_err(|reason| CssCascadeError::UnsupportedComputedCssColor {
                    node,
                    property: "box-shadow",
                    reason: reason.to_owned(),
                })?,
                is_inset: shadow.inset,
            })
        })
        .collect()
}

/// 기본 HTML 화면의 테두리입니다. 입체로 보이는 모양과 반투명한 색도 받습니다.
pub(super) fn computed_root_html_border_paint(
    computed: &ComputedValues,
    node: NodeId,
    border: super::ComputedLayoutBorder,
) -> Result<ComputedBorderPaint, CssCascadeError> {
    computed_border_paint(
        computed,
        node,
        border,
        OpaqueCssSrgb::displayed_paint_from_absolute_color,
        root_html_border_style,
    )
}

fn root_html_border_style(style: BorderStyle) -> Option<ComputedBorderStyle> {
    match style {
        BorderStyle::Solid => Some(ComputedBorderStyle::Solid),
        BorderStyle::Double => Some(ComputedBorderStyle::Double),
        BorderStyle::Groove => Some(ComputedBorderStyle::Groove),
        BorderStyle::Ridge => Some(ComputedBorderStyle::Ridge),
        BorderStyle::Inset => Some(ComputedBorderStyle::Inset),
        BorderStyle::Outset => Some(ComputedBorderStyle::Outset),
        BorderStyle::Dashed => Some(ComputedBorderStyle::Dashed),
        BorderStyle::Dotted => Some(ComputedBorderStyle::Dotted),
        BorderStyle::None | BorderStyle::Hidden => None,
    }
}

/// 기본 HTML 요소의 아우트라인입니다. 선이 없으면 `None`입니다. `auto`의 모양은 운영체제마다 달라서 받지
/// 않습니다. `source_width`는 Stylo가 픽셀에 맞추기 전의 너비입니다.
pub(super) fn computed_outline(
    computed: &ComputedValues,
    node: NodeId,
    source_width: Option<f32>,
    device_pixel_css_px: f64,
) -> Result<Option<crate::ComputedOutline>, CssCascadeError> {
    let style = match computed.clone_outline_style() {
        OutlineStyle::Auto => {
            return Err(CssCascadeError::UnsupportedComputedProperty {
                node,
                property: "outline-style",
                value: "auto".to_owned(),
            });
        }
        OutlineStyle::BorderStyle(style) => root_html_border_style(style),
    };
    let width = source_width.unwrap_or_else(|| computed.clone_outline_width().0.to_f32_px());
    let width = used_width(width, style.is_none(), device_pixel_css_px);
    let Some(style) = style.filter(|_| width > 0.0) else {
        return Ok(None);
    };
    let offset = computed.clone_outline_offset().to_f32_px();
    let color = computed.resolve_color(&computed.clone_outline_color());
    let color = OpaqueCssSrgb::displayed_paint_from_absolute_color(color);
    Ok(Some(crate::ComputedOutline {
        width,
        offset: used_width(offset.abs(), false, device_pixel_css_px).copysign(offset),
        color: color.map_err(|reason| CssCascadeError::UnsupportedComputedCssColor {
            node,
            property: "outline-color",
            reason: reason.to_owned(),
        })?,
        style,
    }))
}

fn computed_border_paint(
    computed: &ComputedValues,
    node: NodeId,
    border: super::ComputedLayoutBorder,
    convert_color: fn(style::color::AbsoluteColor) -> Result<ComputedBackgroundPaint, &'static str>,
    convert_style: fn(BorderStyle) -> Option<ComputedBorderStyle>,
) -> Result<ComputedBorderPaint, CssCascadeError> {
    let side = |width: f32,
                style_name: &'static str,
                style: BorderStyle,
                color_property: &'static str,
                color: style::values::computed::Color|
     -> Result<(ComputedBackgroundPaint, ComputedBorderStyle), CssCascadeError> {
        if width <= 0.0 {
            return Ok((
                ComputedBackgroundPaint::Transparent,
                ComputedBorderStyle::Solid,
            ));
        }
        let style = convert_style(style).ok_or_else(|| {
            CssCascadeError::UnsupportedComputedBorderStyle {
                node,
                property: style_name,
                value: style.to_css_string(),
            }
        })?;
        let color = match color {
            style::values::computed::Color::Absolute(color) => color,
            // Chrome은 색을 정하지 않은 입체 테두리에 글자의 색 대신 정해진 회색을 쓴다.
            style::values::computed::Color::CurrentColor if style.is_shaded() => {
                style::color::AbsoluteColor::srgb_legacy(0xee, 0xee, 0xee, 1.0)
            }
            color => computed.resolve_color(&color),
        };
        let paint = convert_color(color).map_err(|reason| {
            CssCascadeError::UnsupportedComputedBorderColor {
                node,
                property: color_property,
                reason: reason.to_owned(),
            }
        })?;
        Ok((paint, style))
    };

    let (top, top_style) = side(
        border.top,
        "border-top-style",
        computed.clone_border_top_style(),
        "border-top-color",
        computed.clone_border_top_color(),
    )?;
    let (right, right_style) = side(
        border.right,
        "border-right-style",
        computed.clone_border_right_style(),
        "border-right-color",
        computed.clone_border_right_color(),
    )?;
    let (bottom, bottom_style) = side(
        border.bottom,
        "border-bottom-style",
        computed.clone_border_bottom_style(),
        "border-bottom-color",
        computed.clone_border_bottom_color(),
    )?;
    let (left, left_style) = side(
        border.left,
        "border-left-style",
        computed.clone_border_left_style(),
        "border-left-color",
        computed.clone_border_left_color(),
    )?;
    Ok(ComputedBorderPaint {
        top,
        right,
        bottom,
        left,
        styles: [top_style, right_style, bottom_style, left_style],
    })
}

pub fn first_unsupported_runtime_flex_paint_inline_property(
    view: &StyloDocumentView,
) -> Option<(NodeId, String)> {
    super::runtime_layout::first_unsupported_inline_property(view, |property| {
        property == "background-color"
            || property == "flex-wrap"
            || property == "flex-flow"
            || RUNTIME_FLEX_LAYOUT_AUTHOR_PROPERTIES.contains(&property)
    })
}

pub fn first_unsupported_runtime_block_paint_inline_property(
    view: &StyloDocumentView,
) -> Option<(NodeId, String)> {
    super::runtime_layout::first_unsupported_inline_property(view, |property| {
        RUNTIME_BLOCK_PAINT_AUTHOR_PROPERTIES.contains(&property)
    })
}

pub fn first_unsupported_runtime_root_html_block_paint_inline_property(
    view: &StyloDocumentView,
) -> Option<(NodeId, String)> {
    super::runtime_layout::first_unsupported_inline_property(view, |property| {
        RUNTIME_ROOT_HTML_BLOCK_PAINT_AUTHOR_PROPERTIES.contains(&property)
    })
}

pub fn first_unsupported_runtime_block_image_inline_property(
    view: &StyloDocumentView,
) -> Option<(NodeId, String)> {
    super::runtime_layout::first_unsupported_inline_property(view, |property| {
        RUNTIME_BLOCK_IMAGE_AUTHOR_PROPERTIES.contains(&property)
    })
    .or_else(|| first_unsupported_runtime_block_image_object_position_inline_value(view))
}

fn first_unsupported_runtime_block_image_object_position_inline_value(
    view: &StyloDocumentView,
) -> Option<(NodeId, String)> {
    let guard = view.shared_lock().read();
    let mut pending = vec![view.root_handle()];
    while let Some(handle) = pending.pop() {
        if let Some(element) = view.element(handle)
            && let Some(inline_style) = element.data().inline_style.as_ref()
        {
            let block = inline_style.read_with(&guard);
            for declaration in block.declarations() {
                if declaration.id().name().as_ref() != "object-position" {
                    continue;
                }
                let mut value = String::new();
                if declaration.to_css(&mut value).is_err()
                    || !supports_runtime_image_object_position(&value)
                {
                    return Some((handle.id(), "object-position".to_owned()));
                }
            }
        }
        if let Some(children) = view.snapshot().children(handle) {
            let children = children
                .filter(|child| view.is_member(*child))
                .collect::<Vec<_>>();
            pending.extend(children.into_iter().rev());
        }
    }
    None
}

pub(crate) fn supports_runtime_image_object_position(value: &str) -> bool {
    let mut components = value.split_whitespace();
    let Some(x) = components.next() else {
        return false;
    };
    let Some(y) = components.next() else {
        return false;
    };
    if components.next().is_some() {
        return false;
    }
    [x, y].into_iter().all(|component| {
        component
            .strip_suffix('%')
            .and_then(|number| number.parse::<f32>().ok())
            .is_some_and(f32::is_finite)
    })
}

pub fn first_unsupported_runtime_block_formatting_inline_property(
    view: &StyloDocumentView,
) -> Option<(NodeId, String)> {
    super::runtime_layout::first_unsupported_inline_property(view, |property| {
        RUNTIME_BLOCK_FORMATTING_AUTHOR_PROPERTIES.contains(&property)
    })
}

pub fn first_unsupported_runtime_block_positioning_inline_property(
    view: &StyloDocumentView,
) -> Option<(NodeId, String)> {
    super::runtime_layout::first_unsupported_inline_property(view, |property| {
        RUNTIME_BLOCK_POSITIONING_AUTHOR_PROPERTIES.contains(&property)
    })
}
