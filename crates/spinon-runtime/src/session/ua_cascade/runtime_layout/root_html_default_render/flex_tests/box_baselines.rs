use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use serde_json::Value;
use spinon_core::{HostDocumentSnapshot, HostNodeHandle, HostNodeKind, NodeId, StyleRevision};
use spinon_layout::{LayoutOutput, LayoutTextSnapshot, TextLine};
use spinon_render::RuntimeRenderSnapshot;
use spinon_style::ComputedElementStyle;
use spinon_style_to_render::{CurrentLayoutInputs, build_runtime_render_snapshot};

use super::prepared_html;

const CARD_FONTS: &str = r#"Ahem, "Noto Sans KR""#;
const APP: &str = r#"<main id="app">Spinon 루트 HTML</main></body></html>"#;

/// 0.1px까지 다른 값은 같은 값으로 본다.
fn near(actual: &[f32], expected: &[f32]) -> bool {
    actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() <= 0.1)
}

fn numbers(value: &Value) -> Vec<f32> {
    serde_json::from_value(value.clone()).unwrap()
}

pub(super) fn local_name(doc: &HostDocumentSnapshot, handle: HostNodeHandle) -> Option<&str> {
    match doc.node(handle).unwrap().kind() {
        HostNodeKind::Element(element) => Some(element.local_name()),
        _ => None,
    }
}

/// 0.05px보다 가까운 기준선은 계산 오차만 다른 같은 줄로 본다.
fn sorted(mut values: Vec<f32>) -> Vec<f32> {
    values.sort_by(f32::total_cmp);
    values.dedup_by(|next, kept| *next - *kept < 0.05);
    values
}

/// Ahem에 없는 한글은 기준 화면처럼 Noto Sans KR로 쓴다. 인라인 요소의 글자도 문단과 같은 글꼴을 쓴다.
pub(super) fn use_korean_fallback(input: &mut super::super::Input) {
    for style in input.paragraph_styles.values_mut() {
        if style.font_family == "Ahem" {
            style.font_family = CARD_FONTS.into();
        }
    }
    for style in input.inline_run_styles.values_mut() {
        style.font_family = CARD_FONTS.into();
    }
}

/// 카드의 글자에만 Ahem을 쓰고, 화면에 그릴 상자와 글자를 만든다.
pub(super) fn render(
    html: &str,
) -> (
    Arc<HostDocumentSnapshot>,
    super::super::Input,
    RuntimeRenderSnapshot,
) {
    render_at_height(html, 780.)
}

/// [`render`]와 같고 화면의 높이만 다르다.
pub(super) fn render_at_height(
    html: &str,
    height: f32,
) -> (
    Arc<HostDocumentSnapshot>,
    super::super::Input,
    RuntimeRenderSnapshot,
) {
    render_on(html, super::screen(height, 1.))
}

/// [`render`]와 같고 화면이 다르다.
pub(super) fn render_on(
    html: &str,
    viewport: spinon_style::CssViewport,
) -> (
    Arc<HostDocumentSnapshot>,
    super::super::Input,
    RuntimeRenderSnapshot,
) {
    let (doc, root, styles, mut input) = super::prepared_html_on(html, viewport);
    use_korean_fallback(&mut input);
    let out = spinon_style_to_layout::compute_root_html_layout_with_resources(
        &doc,
        root,
        styles,
        viewport,
        input.resources().unwrap(),
    )
    .unwrap();
    let current = CurrentLayoutInputs::for_host_document(&doc, StyleRevision::INITIAL, viewport);
    let rendered = build_runtime_render_snapshot(&doc, root, &out, current).unwrap();
    let rendered = super::super::attach(&doc, root, &out, &input, None, rendered).unwrap();
    (doc, input, rendered)
}

/// 화면에 그리는 상자와 글자의 기준선, 지정한 상자의 입력 대상을 Chrome 좌표와 비교한다.
pub(super) fn compare_scene(html: &str, scene: &str, (from, to): (&str, &str), hits: &[usize]) {
    assert_eq!(html.matches(from).count(), 1);
    let changed = html.replace(from, to);
    let measured = |name: &str| matches!(name, "div" | "button");
    compare_states(html, &changed, scene, measured, hits);
}

/// 이름이 `measured`에 맞는 요소를 두 상태의 문서에서 차례로 비교한다. 자리는 화면에서 잰다.
pub(super) fn compare_states(
    html: &str,
    changed: &str,
    scene: &str,
    measured: impl Fn(&str) -> bool,
    hits: &[usize],
) {
    let scene: Value = serde_json::from_str(scene).unwrap();
    for (state, html) in [("initial", html), ("changed", changed), ("initial", html)] {
        let (doc, input, rendered) = render(html);
        // 블록 자식을 사이에 둔 상자에는 문단이 여러 개 있다.
        let mut glyphs = BTreeMap::<NodeId, Vec<f32>>::new();
        // 목록의 표시는 항목의 글보다 먼저 그린다. Chrome에서 잰 기준선에는 표시가 없다.
        let mut markers: BTreeSet<NodeId> = input.markers.keys().copied().collect();
        for text in rendered.texts() {
            if markers.remove(&text.node_id()) {
                continue;
            }
            let place = rendered.text_place(text.node_id());
            // 돌린 글의 기준선은 Chrome에서 재지 않는다.
            if place.map().is_some_and(|map| !map.is_upright()) {
                continue;
            }
            let text = &*place.shown_text(text);
            let top = text.origin_y_css_px() - place.text_scroll_px()[1] as f32;
            let baselines = text.glyphs().iter();
            let baselines = baselines.map(|glyph| top + glyph.baseline_y_px() as f32);
            glyphs.entry(text.node_id()).or_default().extend(baselines);
        }
        let boxes = super::document_boxes(&rendered);
        let boxes: Vec<_> = boxes
            .iter()
            .filter(|b| {
                let name = local_name(&doc, input.node_handles[&b.node_id()]);
                name.is_some_and(&measured)
            })
            .collect();
        let reference = scene[state].as_array().unwrap();
        assert_eq!(boxes.len(), reference.len(), "{state}");
        for (index, (b, sample)) in boxes.iter().zip(reference).enumerate() {
            let place = rendered.box_place(b.node_id());
            let r = place.shown_box(b).frame_css_px();
            let [across, down] = place.scroll_px().map(|px| px as f32);
            let actual = match place.map() {
                Some(map) => {
                    let edges = [r.x(), r.y(), r.x() + r.width(), r.y() + r.height()];
                    let [left, top, right, bottom] = map.edges(edges.map(f64::from));
                    [left, top, right - left, bottom - top].map(|px| px as f32)
                }
                None => [r.x() - across, r.y() - down, r.width(), r.height()],
            };
            let expected = numbers(&sample["box"]);
            assert!(
                near(&actual, &expected),
                "{state} {index} {expected:?} -> {actual:?}"
            );
            // Flex 상자에 직접 넣은 글자는 텍스트 노드가 소유한다.
            let direct = doc
                .children(input.node_handles[&b.node_id()])
                .unwrap()
                .filter(|child| local_name(&doc, *child).is_none())
                .map(|child| child.id());
            let baselines = std::iter::once(b.node_id())
                .chain(direct)
                .filter_map(|id| glyphs.get(&id))
                .flatten()
                .copied()
                .collect();
            // Chrome은 기준선을 가장 가까운 픽셀에 맞춰 글자를 그린다.
            let expected = numbers(&sample["baselines"]).into_iter();
            let expected = sorted(expected.map(|y| (y + 0.5).floor()).collect());
            let baselines = sorted(baselines);
            assert!(
                near(&baselines, &expected),
                "{state} {index} {expected:?} -> {baselines:?}"
            );
        }
        for &index in hits {
            let [x, y, width, height] = numbers(&reference[index]["box"])[..] else {
                unreachable!()
            };
            let hit = rendered
                .hit_test_css_point(x + width - 1., y + height - 1.)
                .unwrap();
            assert_eq!(hit.node_id(), boxes[index].node_id(), "{state} {index}");
        }
    }
}

/// 텍스트 노드가 줄마다 차지하는 왼쪽 끝과 기준선, 너비를 모은다.
fn fragments(text: &LayoutTextSnapshot, [x, y]: [f32; 2]) -> Vec<[f32; 3]> {
    let is_text = |node| text.input.sources.iter().any(|source| source.node == node);
    text.layout
        .inline_fragments
        .iter()
        .filter(|fragment| is_text(fragment.node))
        .map(|fragment| {
            let baseline = text.layout.lines[fragment.line_index].baseline;
            [x + fragment.rect.x, y + baseline, fragment.rect.width]
        })
        .collect()
}

/// 보이는 글자가 있는 줄의 기준선입니다. Chrome에서 잰 기준선에도 빈 줄은 없습니다.
/// 요소의 여백과 줄바꿈만 있는 줄도 뺍니다.
fn visible_baselines<'a>(
    text: &'a str,
    lines: &'a [TextLine],
    top: f32,
) -> impl Iterator<Item = f32> + 'a {
    let visible = lines
        .iter()
        .filter(|line| line.visible_width > 0. && &text[line.text_range.clone()] != "\n");
    visible.map(move |line| top + line.baseline)
}

/// 공백으로 나눈 낱말이 줄마다 차지하는 왼쪽 끝과 기준선, 너비를 모은다.
fn words(text: &LayoutTextSnapshot, [x, y]: [f32; 2]) -> Vec<[f32; 3]> {
    let content = &text.layout.text;
    let mut words = BTreeMap::<(NodeId, usize, usize), [f32; 2]>::new();
    for run in &text.layout.runs {
        for glyph in &run.glyphs {
            let start = glyph.cluster_text_range.start;
            if content[start..].starts_with(char::is_whitespace) {
                continue;
            }
            // 낱말은 앞의 공백 뒤에서 시작하고 텍스트 노드가 바뀌면 나뉜다.
            let word = content[..start]
                .rfind(char::is_whitespace)
                .map_or(0, |index| index + 1);
            let key = (glyph.sources[0].node, word, run.line_index);
            let edges = words
                .entry(key)
                .or_insert([f32::INFINITY, f32::NEG_INFINITY]);
            edges[0] = edges[0].min(glyph.x);
            edges[1] = edges[1].max(glyph.x + glyph.advance);
        }
    }
    let lines = &text.layout.lines;
    words
        .into_iter()
        .map(|((_, _, line), [left, right])| [x + left, y + lines[line].baseline, right - left])
        .collect()
}

/// 카드 안의 상자와 줄, 글자의 자리입니다.
#[derive(Default)]
struct CardParts {
    boxes: Vec<[f32; 4]>,
    baselines: Vec<f32>,
    texts: Vec<[f32; 3]>,
    words: Vec<[f32; 3]>,
    /// 인라인 요소마다 줄에서 차지하는 테두리 상자
    inlines: BTreeMap<NodeId, Vec<Vec<f32>>>,
}

impl CardParts {
    fn add_text(&mut self, text: &LayoutTextSnapshot, origin: [f32; 2]) {
        let lines = &text.layout.lines;
        let content = &text.layout.text;
        self.baselines
            .extend(visible_baselines(content, lines, origin[1]));
        self.texts.extend(fragments(text, origin));
        self.words.extend(words(text, origin));
        for item in &text.layout.inline_boxes {
            let (x, y) = (origin[0] + item.rect.x, origin[1] + item.rect.y);
            let rects = self.inlines.entry(item.node).or_default();
            rects.push(vec![x, y, item.rect.width, item.rect.height]);
        }
    }
}

/// 카드 안의 상자와 글자의 자리를 카드의 왼쪽 위를 기준으로 모은다.
fn collect(
    doc: &HostDocumentSnapshot,
    out: &LayoutOutput,
    [hidden, inline]: [&BTreeSet<NodeId>; 2],
    card: HostNodeHandle,
) -> CardParts {
    let origin = out.frames[&card.id()];
    let mut parts = CardParts::default();
    let mut pending = vec![card];
    while let Some(handle) = pending.pop() {
        let id = handle.id();
        if hidden.contains(&id) {
            continue;
        }
        if let Some(frame) = out.frames.get(&id) {
            let top = frame.y - origin.y;
            // 글자 없이 `br`만 있는 이름 없는 상자는 첫 `br`이 대표한다. 요소의 상자가 아니다.
            let is_box = local_name(doc, handle).is_some_and(|name| name != "br");
            if handle != card && is_box && !inline.contains(&id) {
                parts
                    .boxes
                    .push([frame.x - origin.x, top, frame.width, frame.height]);
            }
            if let Some(text) = out.text_layouts.get(&id) {
                let edges = out.used_box_edges[&id];
                let top = top + edges.border.top + edges.padding.top;
                let left = frame.x - origin.x + edges.border.left + edges.padding.left;
                parts.add_text(text, [left, top]);
            }
            for segment in out.text_flow_layouts.get(&id).into_iter().flatten() {
                let top = top + segment.frame.y;
                let left = frame.x - origin.x + segment.frame.x;
                parts.add_text(&segment.snapshot, [left, top]);
            }
        }
        let children: Vec<_> = doc.children(handle).unwrap().collect();
        pending.extend(children.into_iter().rev());
    }
    parts.baselines = sorted(parts.baselines);
    parts
}

/// 두 목록에 같은 자리의 글자가 하나씩 짝지어 있는지 확인한다.
fn same_texts(actual: &[[f32; 3]], expected: &Value) -> bool {
    let mut expected: Vec<Vec<f32>> = serde_json::from_value(expected.clone()).unwrap();
    actual.len() == expected.len()
        && actual.iter().all(|text| {
            let found = expected.iter().position(|item| near(text, item));
            found.map(|index| expected.swap_remove(index)).is_some()
        })
}

/// 카드 안에서 보이는 요소의 스타일을 문서 순서대로 모은다.
fn visible_styles<'a>(
    doc: &HostDocumentSnapshot,
    styles: &'a BTreeMap<NodeId, ComputedElementStyle>,
    card: HostNodeHandle,
) -> Vec<&'a ComputedElementStyle> {
    let mut visible = Vec::new();
    let mut pending: Vec<_> = doc.children(card).unwrap().collect();
    pending.reverse();
    while let Some(handle) = pending.pop() {
        let style = styles.get(&handle.id());
        let Some(style) = style.filter(|style| style.properties["display"] != "none") else {
            continue;
        };
        visible.push(style);
        let children = pending.len();
        pending.extend(doc.children(handle).unwrap());
        pending[children..].reverse();
    }
    visible
}

/// 요소마다 글꼴의 모양과 굵기, 크기를 비교한다.
fn same_fonts(styles: &[&ComputedElementStyle], expected: &Value) -> bool {
    let expected = expected.as_array().unwrap();
    let same = |style: &ComputedElementStyle, font: &Value| {
        let size = font[2].as_f64().unwrap() as f32;
        style.properties["font-style"] == font[0].as_str().unwrap()
            && style.properties["font-weight"].parse() == Ok(font[1].as_f64().unwrap())
            && (style.font_size_css_px - size).abs() <= size * 0.001
    };
    styles.len() == expected.len()
        && styles
            .iter()
            .zip(expected)
            .all(|(style, font)| same(style, font))
}

/// 인라인 요소마다 줄에서 차지하는 테두리 상자를 비교한다.
fn same_inlines(
    styles: &[&ComputedElementStyle],
    actual: &BTreeMap<NodeId, Vec<Vec<f32>>>,
    expected: &Value,
) -> bool {
    // 너비가 없는 조각은 아무것도 그리지 않고, 맞닿은 조각은 하나와 똑같이 보인다.
    let drawn = |rects: &[Vec<f32>]| -> Vec<Vec<f32>> {
        let mut drawn = Vec::<Vec<f32>>::new();
        for rect in rects.iter().filter(|rect| rect[2] > 0.) {
            match drawn.last_mut() {
                Some(last) if last[1] == rect[1] && (last[0] + last[2] - rect[0]).abs() < 0.01 => {
                    last[2] += rect[2];
                }
                _ => drawn.push(rect.clone()),
            }
        }
        drawn
    };
    let expected: Vec<Vec<Vec<f32>>> = serde_json::from_value(expected.clone()).unwrap();
    let expected: Vec<_> = expected.iter().map(|rects| drawn(rects)).collect();
    let inlines = styles.iter();
    let inlines: Vec<_> = inlines
        .filter(|style| style.properties["display"] == "inline")
        .map(|style| drawn(actual.get(&style.node_id).map_or(&[], Vec::as_slice)))
        .collect();
    inlines.len() == expected.len()
        && inlines.iter().zip(&expected).all(|(rects, expected)| {
            rects.len() == expected.len() && rects.iter().zip(expected).all(|(a, b)| near(a, b))
        })
}

/// 조건마다 부모와 카드, 안쪽 상자의 크기와 모든 줄의 기준선을 Chrome과 비교한다.
/// `markup`은 부모 바로 아래에 `card` 클래스를 가진 요소를 하나 만든다.
pub(super) fn compare_cases(
    template: &str,
    cases: &str,
    count: usize,
    markup: impl Fn(&Value) -> String,
) {
    let cases: Vec<Value> = serde_json::from_str(cases).unwrap();
    assert_eq!(cases.len(), count);
    let head = template.split_once("<body>").unwrap().0.to_owned() + "<body>";
    let mut errors = Vec::new();
    for items in cases.chunks(30) {
        let body: String = items.iter().map(&markup).collect();
        let (doc, root, styles, mut input) = prepared_html(&format!("{head}{body}{APP}"), 5000.);
        use_korean_fallback(&mut input);
        let viewport = styles.viewport;
        let cards: Vec<HostNodeHandle> = styles
            .elements
            .iter()
            .map(|style| input.node_handles[&style.node_id])
            .filter(|handle| {
                matches!(doc.node(*handle).unwrap().kind(), HostNodeKind::Element(e)
                if e.attributes().iter().any(|(name, value)| {
                    name.local_name() == "class" && value.to_string_lossy() == "card"
                }))
            })
            .collect();
        assert_eq!(cards.len(), items.len());
        let [hidden, inline] = ["none", "inline"].map(|display| {
            let elements = styles.elements.iter();
            elements
                .filter(|style| style.properties["display"] == display)
                .map(|style| style.node_id)
                .collect::<BTreeSet<NodeId>>()
        });
        let elements = styles.elements.iter();
        let fonts = elements.map(|style| (style.node_id, style.clone()));
        let fonts: BTreeMap<_, _> = fonts.collect();
        let out = spinon_style_to_layout::compute_root_html_layout_with_resources(
            &doc,
            root,
            styles,
            viewport,
            input.resources().unwrap(),
        )
        .unwrap_or_else(|error| panic!("{} {error:?}", items[0]))
        .layout;
        for (item, card) in items.iter().zip(cards) {
            let spinon_core::HostParent::Node(parent) = doc.parent(card).unwrap() else {
                unreachable!()
            };
            let (frame, outer) = (out.frames[&card.id()], out.frames[&parent.id()]);
            let actual = [
                frame.x - outer.x,
                frame.y - outer.y,
                frame.width,
                frame.height,
            ];
            let CardParts {
                boxes,
                baselines,
                texts,
                words,
                inlines,
            } = collect(&doc, &out, [&hidden, &inline], card);
            let expected: Vec<Vec<f32>> = serde_json::from_value(item["boxes"].clone()).unwrap();
            let visible = visible_styles(&doc, &fonts, card);
            if !near(&actual, &numbers(&item["box"]))
                || !near(&[outer.width, outer.height], &numbers(&item["outer"]))
                || boxes.len() != expected.len()
                || boxes.iter().zip(&expected).any(|(a, b)| !near(a, b))
                || !near(&baselines, &sorted(numbers(&item["baselines"])))
                || item
                    .get("fonts")
                    .is_some_and(|expected| !same_fonts(&visible, expected))
                || item
                    .get("inlines")
                    .is_some_and(|expected| !same_inlines(&visible, &inlines, expected))
                || [("texts", &texts), ("words", &words)]
                    .into_iter()
                    .any(|(key, actual)| {
                        item.get(key)
                            .is_some_and(|expected| !same_texts(actual, expected))
                    })
            {
                errors.push(format!(
                    "{item} -> {actual:?} {boxes:?} {baselines:?} {} {} {texts:?} {words:?} {inlines:?}",
                    outer.width, outer.height
                ));
            }
        }
    }
    assert!(
        errors.is_empty(),
        "{}건\n{}",
        errors.len(),
        errors.join("\n")
    );
}
