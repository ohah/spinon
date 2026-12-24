use std::collections::BTreeMap;

use serde_json::Value;
use spinon_render::RuntimeRenderText;

use super::box_baselines::render_on;

const REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/root-html-line-positions.json"
));
const DEVICE_REFERENCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/css/references/device-line-positions.json"
));
/// 조건 하나를 놓는 칸의 높이와, 칸에서 카드까지의 거리. 배율이 2.625여도 정수 개의 픽셀이다.
const CELL: i64 = 624;
const TOP: i64 = 40;

/// 덮은 픽셀이 이어지는 `[왼쪽, 오른쪽]` 구간을 줄마다 모은다.
type Rows = BTreeMap<i64, Vec<[i64; 2]>>;

/// 픽셀을 거의 다 덮었다고 볼 값과, 조금이라도 덮었다고 볼 값
const FULL: u8 = 248;
const TOUCHED: u8 = 8;

/// 글자가 `least`보다 많이 덮는 픽셀을 모은다.
fn add_glyphs(rows: &mut Rows, text: &RuntimeRenderText, least: u8) {
    let scale = f64::from(text.device_scale_factor());
    // 문단의 원점은 픽셀에 맞춰져 있다.
    let origin = [text.origin_x_css_px(), text.origin_y_css_px()].map(|value| {
        let pixels = f64::from(value) * scale;
        assert!((pixels - pixels.round()).abs() < 0.01, "{pixels}");
        pixels.round() as i64
    });
    for glyph in text.glyphs() {
        let left = origin[0] + i64::from(glyph.origin_x_px() + glyph.left_px());
        let top = origin[1] + i64::from(glyph.baseline_y_px() + glyph.top_px());
        let width = glyph.width_px() as usize;
        for (y, line) in glyph.pixels().chunks(width).enumerate() {
            for (x, _) in line
                .iter()
                .enumerate()
                .filter(|(_, cover)| **cover >= least)
            {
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

/// 기준과 같은 `[y, 높이, 왼쪽, 오른쪽, …]`으로 줄인다.
fn shortened(rows: &Rows) -> Vec<Vec<i64>> {
    let mut lines = Vec::<Vec<i64>>::new();
    for (&y, spans) in rows {
        let spans = spans.concat();
        match lines.last_mut() {
            Some(last) if last[0] + last[1] == y && last[2..] == spans => last[1] += 1,
            _ => lines.push([vec![y, 1], spans].concat()),
        }
    }
    lines
}

/// `inner`의 구간이 모두 `outer` 안에 있는지 확인한다. 반 픽셀에 걸친 글자의 양 끝은 한 픽셀까지 다르게 본다.
fn is_inside(inner: &Rows, outer: &Rows) -> bool {
    inner.iter().all(|(y, spans)| {
        spans.iter().all(|[left, right]| {
            let around = outer.get(y).into_iter().flatten();
            let mut around = around.map(|[from, to]| from - 1 <= *left && *right <= to + 1);
            right - left <= 1 || around.any(|is_covered| is_covered)
        })
    })
}

#[test]
fn fractional_line_heights_put_glyphs_on_the_same_pixels_as_chrome() {
    compare_rows(REFERENCE, 972);
}

#[test]
fn device_scales_put_glyphs_on_the_same_pixels_as_chrome() {
    compare_rows(DEVICE_REFERENCE, 1080);
}

/// 조건마다 글자가 덮는 픽셀을 Chrome과 비교한다. 조건에 `scale`이 있으면 그 배율의 화면에서 비교한다.
fn compare_rows(reference: &str, count: usize) {
    let reference: Value = serde_json::from_str(reference).unwrap();
    let cases = reference["cases"].as_array().unwrap();
    assert_eq!(cases.len(), count);
    let scale_of = |item: &Value| item["scale"].as_f64().unwrap_or(1.);
    let table = |name: &str, item: &Value, key: &str| {
        reference[name][item[key].as_str().unwrap()]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let mut errors = Vec::new();
    let same_scale = cases.chunk_by(|a, b| scale_of(a) == scale_of(b));
    for items in same_scale.flat_map(|items| items.chunks(20)) {
        let scale = scale_of(&items[0]);
        let [cell, top] = [CELL, TOP].map(|css| {
            let pixels = css as f64 * scale;
            assert_eq!(pixels.fract(), 0.);
            pixels as i64
        });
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
        let (_, _, scene) = render_on(&html, super::screen(height, scale as f32));
        // 글자의 끝이 픽셀을 일부만 덮으면 macOS의 Chrome은 조금 번지게 칠한다. 다 덮은 픽셀은
        // Chrome에도 있어야 하고, Chrome이 칠한 픽셀은 조금이라도 덮은 픽셀이어야 한다.
        let [full, touched] = [FULL, TOUCHED].map(|least| {
            let mut rows = Rows::new();
            for text in scene.texts() {
                add_glyphs(&mut rows, text, least);
            }
            rows
        });
        for (index, item) in items.iter().enumerate() {
            let start = cell * index as i64;
            let [full, touched] = [&full, &touched].map(|rows| -> Rows {
                let rows = rows.range(start..start + cell);
                rows.map(|(y, spans)| (y - start - top, merged(spans.clone())))
                    .collect()
            });
            let expected = chrome_rows(item);
            if !is_inside(&full, &expected) || !is_inside(&expected, &touched) {
                errors.push(format!(
                    "{item}\n  Spinon {:?}\n  T {:?} {} {}",
                    shortened(&full),
                    shortened(&touched),
                    is_inside(&full, &expected),
                    is_inside(&expected, &touched)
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
