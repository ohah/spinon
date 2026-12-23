use std::collections::BTreeMap;

use serde_json::Value;
use spinon_render::RuntimeRenderText;

use super::box_baselines::render_at_height;

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-line-positions.json"
));
/// 조건 하나를 놓는 칸의 높이와, 칸에서 카드까지의 거리
const CELL: i64 = 620;
const TOP: i64 = 40;

/// 반보다 많이 덮은 픽셀이 이어지는 `[왼쪽, 오른쪽]` 구간을 줄마다 모은다.
type Rows = BTreeMap<i64, Vec<[i64; 2]>>;

/// 화면의 배율이 1일 때 글자가 덮는 픽셀을 모은다.
fn add_glyphs(rows: &mut Rows, text: &RuntimeRenderText) {
    assert_eq!(text.device_scale_factor(), 1.);
    // 문단의 원점은 픽셀에 맞춰져 있다.
    let origin = [text.origin_x_css_px(), text.origin_y_css_px()].map(|value| {
        assert_eq!(value.fract(), 0.);
        value as i64
    });
    for glyph in text.glyphs() {
        let left = origin[0] + i64::from(glyph.origin_x_px() + glyph.left_px());
        let top = origin[1] + i64::from(glyph.baseline_y_px() + glyph.top_px());
        let width = glyph.width_px() as usize;
        for (y, line) in glyph.pixels().chunks(width).enumerate() {
            for (x, _) in line.iter().enumerate().filter(|(_, cover)| **cover >= 128) {
                let x = left + x as i64;
                rows.entry(top + y as i64).or_default().push([x, x + 1]);
            }
        }
    }
}

fn merged(mut spans: Vec<[i64; 2]>) -> Vec<[i64; 2]> {
    spans.sort_unstable();
    let mut merged = Vec::<[i64; 2]>::new();
    for [left, right] in spans {
        match merged.last_mut() {
            Some(last) if left <= last[1] => last[1] = last[1].max(right),
            _ => merged.push([left, right]),
        }
    }
    merged
}

fn chrome_rows(item: &Value) -> Rows {
    let lines: Vec<Vec<i64>> = serde_json::from_value(item["rows"].clone()).unwrap();
    let rows = lines.iter().flat_map(|line| {
        let spans = line[2..].chunks(2).map(|span| [span[0], span[1]]);
        let spans: Vec<_> = spans.collect();
        (line[0]..line[0] + line[1]).map(move |y| (y, spans.clone()))
    });
    rows.collect()
}

/// 세로는 픽셀까지 같아야 한다. 가로는 반 픽셀에 걸친 글자의 끝을 한 픽셀까지 다르게 볼 수 있다.
fn same_rows(actual: &Rows, expected: &Rows) -> bool {
    actual.len() == expected.len()
        && actual.iter().zip(expected).all(|((y, a), (row, b))| {
            let near =
                |(a, b): (&[i64; 2], &[i64; 2])| (0..2).all(|side| (a[side] - b[side]).abs() <= 1);
            y == row && a.len() == b.len() && a.iter().zip(b).all(near)
        })
}

#[test]
fn fractional_line_heights_put_glyphs_on_the_same_pixels_as_chrome() {
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 972);
    let table = |name: &str, item: &Value, key: &str| {
        reference[name][item[key].as_str().unwrap()]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let mut errors = Vec::new();
    for items in cases.chunks(20) {
        let cards: String = items
            .iter()
            .map(|item| {
                let style = [("heights", "height"), ("sizes", "size"), ("places", "place"), ("aligns", "align")];
                let style = style.map(|(name, key)| table(name, item, key)).join(";");
                let content = table("contents", item, "content");
                format!(r#"<div style="box-sizing:border-box;height:{CELL}px;padding-top:{TOP}px"><div style="{style}">{content}</div></div>"#)
            })
            .collect();
        let html = format!(
            "<!doctype html><html><head></head><body style=\"margin:0\">{cards}<main id=\"app\">Spinon 루트 HTML</main></body></html>"
        );
        let height = (CELL * items.len() as i64 + 100) as f32;
        let (_, _, scene) = render_at_height(&html, height);
        let mut rows = Rows::new();
        for text in scene.texts() {
            add_glyphs(&mut rows, text);
        }
        for (index, item) in items.iter().enumerate() {
            let top = CELL * index as i64 + TOP;
            let actual: Rows = rows
                .range(top - TOP..top - TOP + CELL)
                .map(|(y, spans)| (y - top, merged(spans.clone())))
                .collect();
            let expected = chrome_rows(item);
            if !same_rows(&actual, &expected) {
                errors.push(format!(
                    "{item}\n  Chrome {expected:?}\n  Spinon {actual:?}"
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
