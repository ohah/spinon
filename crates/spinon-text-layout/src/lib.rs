//! 고정 글꼴·제한된 inline profile을 위한 Parley adapter입니다.

mod engine;
mod error;
mod model;
mod normalize;
mod raster;
mod snapshot;
mod truncate;
mod wrapping;

pub use engine::TextLayoutEngine;
pub use engine::decorations::{
    DecorationRect, DecorationThickness, ParagraphDecorations, TextDecoration,
};
pub use error::TextLayoutError;
pub use model::{
    BOX_CHARACTER, FontStyleMode, HyphensMode, InlineBoxStyle, InlineEdges, InlineRunStyle,
    LigatureMode, LineBreakMode, MAX_INLINE_DEPTH, OverflowWrapMode, ParagraphBoxSize,
    ParagraphInput, ParagraphStyle, TabSize, TextAlignMode, TextDirection, TextIndentFlags,
    TextSource, TextTransformMode, VerticalAlign, VerticalAligns, WhiteSpaceMode, WordBreakMode,
};
pub use raster::{GlyphBitmap, GlyphBitmapContent, TextGlyphRaster, TextGlyphRasterSnapshot};
pub use snapshot::{
    FontMetricsSnapshot, FontRegistryRevision, InlineBoxFragment, InlineFragment,
    LogicalIntrinsicSize, PlacedParagraphBox, TextCaret, TextGlyph, TextIntrinsicInlineSizes,
    TextIntrinsicLogicalSizes, TextLayoutSnapshot, TextLine, TextNodeFragment, TextRect, TextRun,
    TextSourceRange,
};
pub use truncate::{HiddenContent, LineEndings};
