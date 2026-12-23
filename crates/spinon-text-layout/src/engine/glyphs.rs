use std::{collections::BTreeMap, ops::Range};

use spinon_core::NodeId;

use crate::{TextGlyph, TextLayoutError, normalize::positioned_sources};

use super::valid_text_range;

/// 한 스타일로 그리는 글자입니다. Parley의 run 하나에 여러 스타일이 들어갈 수 있습니다.
pub(super) struct StyledGlyphs {
    pub(super) glyphs: Vec<TextGlyph>,
    pub(super) text_range: Range<usize>,
    pub(super) cluster_range: Range<usize>,
}

/// 굵기만 다르고 글꼴이 같은 글자처럼, 모양을 함께 정한 run에서 스타일마다 읽을 글자의 시작을 셉니다.
#[derive(Default)]
pub(super) struct RunCursor {
    run: Option<(usize, Range<usize>)>,
    next_glyph: usize,
}

impl RunCursor {
    fn take<B: parley::style::Brush>(
        &mut self,
        glyph_run: &parley::layout::GlyphRun<'_, B>,
        count: usize,
    ) -> Range<usize> {
        let run = glyph_run.run();
        let key = Some((run.index(), run.cluster_range()));
        if self.run != key {
            self.run = key;
            self.next_glyph = 0;
        }
        let start = self.next_glyph;
        self.next_glyph += count;
        start..self.next_glyph
    }
}

pub(super) fn positioned_glyphs_with_sources<B: parley::style::Brush>(
    glyph_run: &parley::layout::GlyphRun<'_, B>,
    cursor: &mut RunCursor,
    normalized: &crate::normalize::NormalizedText,
    paragraph: NodeId,
) -> Result<StyledGlyphs, TextLayoutError> {
    let run = glyph_run.run();
    let clusters = run
        .clusters()
        .map(|cluster| {
            (
                cluster.text_range(),
                cluster.is_ligature_start(),
                cluster.is_ligature_continuation(),
            )
        })
        .collect::<Vec<_>>();
    let mut shaped_ranges = clusters
        .iter()
        .map(|(range, _, _)| range.clone())
        .collect::<Vec<_>>();
    let mut cluster_indices = BTreeMap::new();
    for (index, (range, _, _)) in clusters.iter().enumerate() {
        if cluster_indices.insert(range.start, index).is_some() {
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        }
    }

    let mut start = 0;
    while start < clusters.len() {
        if clusters[start].2 {
            // glyph가 다른 위치에 연결된 atom의 중간에서 line/run을 시작하지 않습니다.
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        }
        let mut end = start + 1;
        if clusters[start].1 {
            while end < clusters.len() && clusters[end].2 {
                end += 1;
            }
        }
        let mut full_range = clusters[start].0.clone();
        for cluster in &clusters[start + 1..end] {
            if full_range.end != cluster.0.start {
                return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
            }
            full_range.end = cluster.0.end;
        }
        for range in &mut shaped_ranges[start..end] {
            *range = full_range.clone();
        }
        start = end;
    }

    let mut expected = Vec::new();
    for cluster in run.visual_clusters() {
        let range = cluster.text_range();
        let Some(&index) = cluster_indices.get(&range.start) else {
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        };
        if clusters[index].0 != range {
            return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
        }
        for glyph in cluster.glyphs() {
            expected.push((glyph.id, shaped_ranges[index].clone()));
        }
    }

    let positioned = glyph_run.positioned_glyphs().collect::<Vec<_>>();
    let taken = cursor.take(glyph_run, positioned.len());
    let whole_run = taken == (0..expected.len());
    let expected = expected
        .get(taken)
        .filter(|glyphs| !glyphs.is_empty())
        .ok_or(TextLayoutError::InvalidGlyphLayout(paragraph))?;
    let (text_range, cluster_range) = if whole_run {
        (run.text_range(), run.cluster_range())
    } else {
        let start = expected.iter().map(|(_, range)| range.start).min();
        let end = expected.iter().map(|(_, range)| range.end).max();
        let text_range = start.unwrap_or_default()..end.unwrap_or_default();
        let before = |offset: usize| {
            let starts = clusters.iter().map(|(range, _, _)| range.start);
            run.cluster_range().start + starts.filter(|&start| start < offset).count()
        };
        let cluster_range = before(text_range.start)..before(text_range.end);
        (text_range, cluster_range)
    };
    let glyphs = positioned
        .into_iter()
        .zip(expected.iter().cloned())
        .map(|(glyph, (expected_id, cluster_text_range))| {
            if glyph.id == 0 {
                return Err(TextLayoutError::MissingGlyphCoverage {
                    paragraph,
                    text_range: cluster_text_range,
                });
            }
            if glyph.id != expected_id
                || !valid_text_range(&cluster_text_range, &normalized.text)
                || ![glyph.x, glyph.y, glyph.advance]
                    .iter()
                    .all(|value| value.is_finite())
            {
                return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
            }
            let sources = positioned_sources(&normalized.sources, &cluster_text_range);
            if sources.is_empty() {
                return Err(TextLayoutError::InvalidGlyphLayout(paragraph));
            }
            Ok(TextGlyph {
                id: glyph.id,
                x: glyph.x,
                y: glyph.y,
                advance: glyph.advance,
                cluster_text_range,
                sources,
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(StyledGlyphs {
        glyphs,
        text_range,
        cluster_range,
    })
}
