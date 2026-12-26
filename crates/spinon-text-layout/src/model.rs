use spinon_core::{NodeId, TextOrientation, WritingMode};

/// 인라인 요소를 중첩할 수 있는 깊이입니다. Chrome의 HTML 파서가 만드는 문서의 최대 깊이와 같습니다.
pub const MAX_INLINE_DEPTH: usize = 512;

/// 제한된 inline span의 CSS px 면별 크기입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InlineEdges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// 인라인 요소의 고정 px 테두리와 여백입니다. 위아래 `margin`은 배치에 영향을 주지 않으므로 받지 않습니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InlineBoxStyle {
    pub border: InlineEdges,
    pub padding: InlineEdges,
    pub margin_left: f32,
    pub margin_right: f32,
    /// 요소의 `direction`입니다. 여러 줄에 걸친 요소의 시작하는 여백이 놓이는 쪽을 정합니다. `Auto`이면 문단의 방향을
    /// 따릅니다.
    pub direction: TextDirection,
}

impl InlineBoxStyle {
    /// 시작하는 여백이 오른쪽에 있는지 여부입니다.
    pub(crate) fn starts_on_right(self, paragraph_is_rtl: bool) -> bool {
        match self.direction {
            TextDirection::Auto => paragraph_is_rtl,
            TextDirection::Ltr => false,
            TextDirection::Rtl => true,
        }
    }

    pub(crate) fn is_empty(self) -> bool {
        self.border.is_zero()
            && self.padding.is_zero()
            && self.margin_left == 0.0
            && self.margin_right == 0.0
    }

    /// 가로로 여백과 테두리가 없습니다.
    pub(crate) fn is_flat(self) -> bool {
        self.is_flat_on_left() && self.is_flat_on_right()
    }

    pub(crate) fn is_flat_on_left(self) -> bool {
        self.margin_left == 0.0 && self.border.left == 0.0 && self.padding.left == 0.0
    }

    pub(crate) fn is_flat_on_right(self) -> bool {
        self.margin_right == 0.0 && self.border.right == 0.0 && self.padding.right == 0.0
    }

    pub(crate) fn is_valid(self) -> bool {
        [
            self.border.top,
            self.border.right,
            self.border.bottom,
            self.border.left,
            self.padding.top,
            self.padding.right,
            self.padding.bottom,
            self.padding.left,
        ]
        .into_iter()
        .all(|edge| edge.is_finite() && edge >= 0.0)
            && self.left_edge().is_finite()
            && self.right_edge().is_finite()
            && self.block_start().is_finite()
            && self.block_end().is_finite()
    }

    /// 요소의 왼쪽 끝에서 글자까지의 너비입니다. `margin`이 음수이면 0보다 작을 수 있습니다.
    pub fn left_edge(self) -> f32 {
        self.margin_left + self.border.left + self.padding.left
    }

    /// 글자에서 요소의 오른쪽 끝까지의 너비입니다.
    pub fn right_edge(self) -> f32 {
        self.margin_right + self.border.right + self.padding.right
    }

    pub(crate) fn block_start(self) -> f32 {
        self.border.top + self.padding.top
    }

    pub(crate) fn block_end(self) -> f32 {
        self.border.bottom + self.padding.bottom
    }
}

impl InlineEdges {
    fn is_zero(self) -> bool {
        self.top == 0.0 && self.right == 0.0 && self.bottom == 0.0 && self.left == 0.0
    }
}

/// C15.1에서 고정하는 공백 처리 profile입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WhiteSpaceMode {
    Normal,
    NoWrap,
    Pre,
    /// 제한된 `pre` tab profile에서 computed CSS `tab-size`를 전달합니다.
    PreWithTabSize(TabSize),
    PreLine,
    PreWrap,
    BreakSpaces,
}

impl WhiteSpaceMode {
    /// 이어진 공백과 줄바꿈을 그대로 두는지 여부입니다.
    pub(crate) fn preserves_spaces(self) -> bool {
        !matches!(self, Self::Normal | Self::NoWrap | Self::PreLine)
    }

    /// 줄을 나눌 수 있는지 여부입니다.
    pub fn wraps(self) -> bool {
        !matches!(self, Self::NoWrap | Self::Pre | Self::PreWithTabSize(_))
    }
}

/// C11.4 익명 Grid `pre` fixture에서 허용하는 computed CSS `tab-size` 값입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TabSize {
    Number(f32),
    LengthPx(f32),
}

impl TabSize {
    pub(crate) fn is_valid(self) -> bool {
        match self {
            Self::Number(value) | Self::LengthPx(value) => value.is_finite() && value >= 0.0,
        }
    }

    pub(crate) fn interval_px(self, space_advance: f32) -> f32 {
        match self {
            Self::Number(value) => value * space_advance,
            Self::LengthPx(value) => value,
        }
    }
}

impl Default for TabSize {
    fn default() -> Self {
        Self::Number(8.0)
    }
}

/// C15.1에서 고정하는 단어 경계 profile입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WordBreakMode {
    Normal,
    BreakWord,
    BreakAll,
    KeepAll,
}

/// C11.4 anonymous Grid text profile에서 명시하는 `hyphens` 동작입니다.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HyphensMode {
    None,
    Manual,
    /// 영어 고정 사전 fixture에서만 자동 분절을 사용합니다.
    Auto,
}

/// C11.4 anonymous Grid text profile의 computed CSS `overflow-wrap` 값입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum OverflowWrapMode {
    #[default]
    Normal,
    Anywhere,
    BreakWord,
}

/// C11.4 anonymous Grid text profile의 computed CSS `text-transform` 값입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextTransformMode {
    #[default]
    None,
    Uppercase,
    Lowercase,
    Capitalize,
    FullWidth,
    FullSizeKana,
}

/// 줄 안에서 글자를 놓는 자리를 정하는 computed CSS `text-align` 값입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextAlignMode {
    #[default]
    Start,
    End,
    Left,
    Right,
    Center,
    Justify,
}

/// C15.3의 고정 paragraph base direction입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextDirection {
    #[default]
    Auto,
    Ltr,
    Rtl,
}

/// C15.3 intrinsic text layout에 전달하는 CSS `line-break` strictness입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LineBreakMode {
    Loose,
    Normal,
    #[default]
    Strict,
}

/// C15.3의 고정 OpenType ligature 선택입니다.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LigatureMode {
    #[default]
    Normal,
    None,
}

/// C04.12 text runtime에서 CSS `font-style`이 계산한 범위입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FontStyleMode {
    #[default]
    Normal,
    Italic,
    Oblique(f32),
}

impl FontStyleMode {
    fn is_valid(self) -> bool {
        match self {
            Self::Normal | Self::Italic => true,
            Self::Oblique(angle) => angle.is_finite() && (-90.0..=90.0).contains(&angle),
        }
    }
}

/// 계산된 cascade를 대신하지 않는 내부 fixture 글꼴 입력입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ParagraphStyle {
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub line_height_is_normal: bool,
    pub font_weight: f32,
    pub font_style: FontStyleMode,
    /// 제한 text profile에서 사용하는 computed CSS `letter-spacing` (CSS px)입니다.
    pub letter_spacing: f32,
    /// 줄 끝의 글자 뒤에도 `letter_spacing`을 둘지 정합니다. Chrome은 줄 끝에도 두고,
    /// CSS Text 명세는 두지 않습니다.
    pub trailing_letter_spacing: bool,
    /// 제한 text profile에서 사용하는 computed CSS `word-spacing` (CSS px)입니다.
    pub word_spacing: f32,
    /// Computed CSS `text-indent` 길이 (CSS px)입니다. 대상 line은 아래 flags가 정합니다.
    pub text_indent: f32,
    /// `text-indent`에서 상자의 너비에 비례하는 몫입니다. `1.0`이 100%이며 `text_indent`에
    /// 더합니다. 내용으로 너비를 정할 때는 0으로 봅니다.
    pub text_indent_percent: f32,
    /// 제한 profile에서 `text-indent`가 적용되는 line 집합을 정하는 computed flags입니다.
    pub text_indent_flags: TextIndentFlags,
    /// 제한 text profile에서 layout용 normalized text에 적용하는 computed 변환입니다.
    pub text_transform: TextTransformMode,
    pub text_align: TextAlignMode,
    pub white_space: WhiteSpaceMode,
    pub word_break: WordBreakMode,
    /// `Some`일 때만 C11.4의 제한된 soft-hyphen profile을 적용합니다.
    pub hyphens: Option<HyphensMode>,
    pub overflow_wrap: OverflowWrapMode,
    /// Parley에 줄바꿈 언어를 전달할 제한된 BCP 47 태그입니다.
    pub locale: Option<String>,
    pub direction: TextDirection,
    /// Paragraph의 computed writing mode입니다. Glyph rotation/painting은 담당하지 않습니다.
    pub writing_mode: WritingMode,
    /// Paragraph의 computed text orientation입니다. Glyph rotation/painting은 담당하지 않습니다.
    pub text_orientation: TextOrientation,
    pub line_break: LineBreakMode,
    pub ligatures: LigatureMode,
    /// 문단의 높이에 넣는 줄의 수입니다. 나머지 줄은 문단의 아래로 넘칩니다.
    pub max_lines: Option<std::num::NonZeroU32>,
}

/// 제한 text profile에서 `text-indent`의 `hanging`·`each-line` 동작을 보존합니다.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextIndentFlags {
    pub each_line: bool,
    pub hanging: bool,
}

impl ParagraphStyle {
    /// 줄의 너비에서 빼는 줄 끝 글자 간격입니다.
    pub(crate) fn suppressed_letter_spacing(&self) -> f32 {
        if self.trailing_letter_spacing {
            0.0
        } else {
            self.letter_spacing
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if self.font_family.trim().is_empty() {
            return Err("font-family");
        }
        if !self.font_size.is_finite() || self.font_size < 0.0 {
            return Err("font-size");
        }
        if !self.line_height_is_normal && (!self.line_height.is_finite() || self.line_height < 0.0)
        {
            return Err("line-height");
        }
        if !self.font_weight.is_finite() || !(1.0..=1000.0).contains(&self.font_weight) {
            return Err("font-weight");
        }
        if !self.font_style.is_valid() {
            return Err("font-style");
        }
        if !self.letter_spacing.is_finite() {
            return Err("letter-spacing");
        }
        if !self.word_spacing.is_finite() {
            return Err("word-spacing");
        }
        if !self.text_indent.is_finite() || !self.text_indent_percent.is_finite() {
            return Err("text-indent");
        }
        if let WhiteSpaceMode::PreWithTabSize(tab_size) = self.white_space
            && !tab_size.is_valid()
        {
            return Err("tab-size");
        }
        if self.locale.as_ref().is_some_and(|locale| {
            locale.trim() != locale || locale.parse::<parley::style::Language>().is_err()
        }) {
            return Err("locale");
        }
        Ok(())
    }
}

impl Default for ParagraphStyle {
    fn default() -> Self {
        Self {
            font_family: String::new(),
            font_size: 0.0,
            line_height: 0.0,
            line_height_is_normal: false,
            font_weight: 400.0,
            font_style: FontStyleMode::Normal,
            letter_spacing: 0.0,
            trailing_letter_spacing: false,
            word_spacing: 0.0,
            text_indent: 0.0,
            text_indent_percent: 0.0,
            text_indent_flags: TextIndentFlags::default(),
            text_transform: TextTransformMode::None,
            text_align: TextAlignMode::Start,
            max_lines: None,
            white_space: WhiteSpaceMode::Normal,
            word_break: WordBreakMode::Normal,
            hyphens: None,
            overflow_wrap: OverflowWrapMode::Normal,
            locale: None,
            direction: TextDirection::Auto,
            writing_mode: WritingMode::HorizontalTb,
            text_orientation: TextOrientation::Mixed,
            line_break: LineBreakMode::default(),
            ligatures: LigatureMode::default(),
        }
    }
}

/// C15.2b fixture에서 하나의 inline owner가 상속할 글꼴 속성입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineRunStyle {
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub line_height_is_normal: bool,
    pub font_weight: f32,
    pub font_style: FontStyleMode,
    pub letter_spacing: f32,
    pub word_spacing: f32,
    pub text_transform: TextTransformMode,
    pub white_space: WhiteSpaceMode,
    pub word_break: WordBreakMode,
    pub overflow_wrap: OverflowWrapMode,
}

impl InlineRunStyle {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.font_family.trim().is_empty() {
            return Err("font-family");
        }
        if !self.font_size.is_finite() || self.font_size <= 0.0 {
            return Err("font-size");
        }
        if !self.line_height_is_normal && (!self.line_height.is_finite() || self.line_height < 0.0)
        {
            return Err("line-height");
        }
        if !self.font_weight.is_finite() || !(1.0..=1000.0).contains(&self.font_weight) {
            return Err("font-weight");
        }
        if !self.font_style.is_valid() {
            return Err("font-style");
        }
        if !self.letter_spacing.is_finite() {
            return Err("letter-spacing");
        }
        if !self.word_spacing.is_finite() {
            return Err("word-spacing");
        }
        Ok(())
    }
}

impl Default for InlineRunStyle {
    fn default() -> Self {
        Self {
            font_family: String::new(),
            font_size: 0.0,
            line_height: 0.0,
            line_height_is_normal: false,
            font_weight: 400.0,
            font_style: FontStyleMode::Normal,
            letter_spacing: 0.0,
            word_spacing: 0.0,
            text_transform: TextTransformMode::None,
            white_space: WhiteSpaceMode::Normal,
            word_break: WordBreakMode::Normal,
            overflow_wrap: OverflowWrapMode::Normal,
        }
    }
}

/// 텍스트 노드와 그 텍스트를 감싸는 상속형 inline span 경로입니다. 글이 없는 요소는 `node`에 요소 자신을,
/// `text`에 빈 글을 적습니다.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextSource {
    pub node: NodeId,
    pub inline_ancestors: Vec<NodeId>,
    pub text: String,
    /// `br`처럼 공백 처리 방식과 관계없이 줄을 바꿉니다. `text`는 `"\n"`이어야 합니다.
    pub is_line_break: bool,
}

impl TextSource {
    /// 글이 없는 인라인 요소입니다. `node`가 요소 자신이고 `text`가 비어 있습니다.
    pub fn is_empty_element(&self) -> bool {
        self.text.is_empty() && self.inline_ancestors.last() == Some(&self.node)
    }
}

/// 글 사이에 놓은 상자가 문단에서 차지하는 자리의 글자입니다. CSS도 이 글자가 있는 것으로 봅니다.
pub const BOX_CHARACTER: char = '\u{fffc}';

/// 글 사이에 한 글자처럼 놓는 상자의 크기입니다. 바깥 여백까지 더하므로 음수일 수도 있습니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParagraphBoxSize {
    pub width: f32,
    /// 상자가 글의 기준선 위로 차지하는 높이
    pub ascent: f32,
    /// 상자가 글의 기준선 아래로 차지하는 높이
    pub descent: f32,
    /// `width`에 들어 있는 왼쪽 여백
    pub margin_left: f32,
    /// 줄을 나눌 자리만 만듭니다. 크기가 없고, 놓은 상자에 넣지 않습니다.
    pub is_break: bool,
}

/// 글 사이의 요소나 상자를 줄 안에서 위아래로 놓는 자리입니다. CSS의 `vertical-align`입니다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum VerticalAlign {
    #[default]
    Baseline,
    Sub,
    Super,
    TextTop,
    TextBottom,
    Middle,
    Top,
    Bottom,
    /// 기준선을 위로 올리는 거리입니다. `percent`는 요소의 `line-height`에 대한 비율이며 `1.0`이
    /// 100%입니다.
    Length {
        px: f32,
        percent: f32,
    },
}

/// 문단의 요소와 상자를 줄 안에서 위아래로 놓는 데 쓰는 값입니다.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VerticalAligns {
    /// 기준선에 맞추지 않는 인라인 요소와 상자의 자리
    pub aligns: std::collections::BTreeMap<NodeId, VerticalAlign>,
    /// 배경이나 여백이 있어 줄에서 자기 상자를 만드는 인라인 요소
    pub boxed: std::collections::BTreeSet<NodeId>,
}

/// 하나의 Block 안에서 source order로 연결할 paragraph입니다.
#[derive(Clone, Debug, PartialEq)]
pub struct ParagraphInput {
    pub node: NodeId,
    pub sources: Vec<TextSource>,
    pub style: ParagraphStyle,
    /// 글 사이에 놓는 이미지와 `inline-block` 상자입니다. 상자마다 `BOX_CHARACTER` 한 글자가 든 source가
    /// 있어야 합니다.
    pub boxes: std::collections::BTreeMap<NodeId, ParagraphBoxSize>,
    pub vertical_aligns: VerticalAligns,
    /// 장식된 inline owner의 고정 px border/padding만 저장합니다.
    pub inline_styles: std::collections::BTreeMap<NodeId, InlineBoxStyle>,
    /// C15.2b에서 명시한 inline owner의 family/size/line-height override입니다.
    pub inline_run_styles: std::collections::BTreeMap<NodeId, InlineRunStyle>,
}

impl ParagraphInput {
    /// 바깥 요소부터 놓은 `owners`의 가장 안쪽에 있는 글의 공백 처리 방법입니다.
    pub fn white_space_in(&self, owners: &[NodeId]) -> WhiteSpaceMode {
        crate::wrapping::WrapStyle::of(self, owners).white_space
    }
}
