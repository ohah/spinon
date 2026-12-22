use super::c12_4_multiple_hidden::render;
use super::c12_4_visibility_hidden::{HTML, runtime_inputs, runtime_inputs_in_viewport, viewport};
use super::{FaultInjectingReserve, build_runtime_render_snapshot_with_reserve};
use crate::StyleRenderError;
use serde_json::Value;
use spinon_style::CssViewport;

const FIXTURE: &str = include_str!("../../../../../tests/fixtures/css/c12/flex-paint-order.json");
const REFERENCE: &str =
    include_str!("../../../../../tests/fixtures/css/references/c12-4-flex-paint-order.json");

/// 같은 자리에 겹친 Flex 자식의 순서를 고정 Chrome의 픽셀 순서와 대조한다.
/// 한 문서에 같은 종류의 자식을 두고 `order` 조합만 바꾼 장면을 나란히 놓는다.
#[test]
fn overlapping_flex_children_match_chrome_pixel_order() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let reference: Value = serde_json::from_str(REFERENCE).unwrap();
    let size = fixture["size"].as_u64().unwrap();
    let orders: Vec<i64> = fixture["orders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|order| order.as_i64().unwrap())
        .collect();
    let mut compared = 0;
    let mut mismatches = Vec::new();
    for (direction, rows) in reference["topToBottom"].as_object().unwrap() {
        let margin = fixture["directions"][direction].as_str().unwrap();
        for (key, expected) in rows.as_object().unwrap() {
            let kinds: Vec<&str> = key.split('+').collect();
            let expected: Vec<&str> = expected.as_str().unwrap().split(' ').collect();
            assert_eq!(expected.len(), orders.len().pow(kinds.len() as u32));
            let width = size * expected.len() as u64;
            let mut styles = vec![format!(
                "display:block;position:relative;width:{width}px;height:{size}px;background-color:#111111"
            )];
            let mut parents = vec![None];
            let mut children = Vec::new();
            for scene in 0..expected.len() {
                let x = scene as u64 * size;
                let container = styles.len();
                styles.push(format!(
                    "display:flex;position:absolute;z-index:0;left:{x}px;top:0;width:{size}px;height:{size}px;flex-direction:{direction};align-items:flex-start;justify-content:flex-start"
                ));
                parents.push(Some(0));
                for (child, kind) in kinds.iter().enumerate() {
                    let place = orders.len().pow((kinds.len() - 1 - child) as u32);
                    let order = orders[scene / place % orders.len()];
                    let item = styles.len();
                    let mut parent = container;
                    for (depth, style) in fixture["kinds"][kind]
                        .as_array()
                        .unwrap()
                        .iter()
                        .enumerate()
                    {
                        let mut style = style
                            .as_str()
                            .unwrap()
                            .replace(
                                "{item}",
                                &format!(
                                    "flex:0 0 {size}px;width:{size}px;height:{size}px;{margin}"
                                ),
                            )
                            .replace(
                                "{absolute}",
                                &format!(
                                    "position:absolute;left:0;top:0;width:{size}px;height:{size}px"
                                ),
                            )
                            .replace(
                                "{fixed}",
                                &format!(
                                    "position:fixed;left:{x}px;top:0;width:{size}px;height:{size}px"
                                ),
                            );
                        if depth == 0 {
                            style.push_str(&format!(";order:{order}"));
                        }
                        parents.push(Some(parent));
                        parent = styles.len();
                        styles.push(style);
                    }
                    children.push((item, parent));
                }
            }
            let styles: Vec<&str> = styles.iter().map(String::as_str).collect();
            let (input, nodes) = runtime_inputs_in_viewport(
                &styles,
                &parents,
                &vec!["div"; styles.len()],
                &vec![HTML; styles.len()],
                &[],
                CssViewport {
                    width_css_px: width as f32,
                    height_css_px: size as f32,
                    ..viewport()
                },
            );
            let snapshot = render(&input).unwrap();
            for (scene, expected) in expected.iter().enumerate() {
                let boxes = &children[scene * kinds.len()..][..kinds.len()];
                // 투명한 바깥 항목이 입력 대상이면 기준에 `@i자식`으로 적혀 있다.
                let (expected_paint, expected_target) = expected
                    .split_once('@')
                    .unwrap_or((expected, &expected[..1]));
                let label = |node| {
                    boxes
                        .iter()
                        .enumerate()
                        .find_map(|(child, &(item, painted))| {
                            if nodes[painted] == node {
                                Some(child.to_string())
                            } else {
                                (nodes[item] == node).then(|| format!("i{child}"))
                            }
                        })
                };
                let paint: String = snapshot
                    .boxes()
                    .iter()
                    .rev()
                    .filter_map(|b| label(b.node_id()))
                    .filter(|name| !name.starts_with('i'))
                    .collect();
                let center = (scene as f32 + 0.5) * size as f32;
                let target = snapshot
                    .hit_test_css_point(center, size as f32 / 2.)
                    .and_then(|b| label(b.node_id()));
                if paint != expected_paint || target.as_deref() != Some(expected_target) {
                    mismatches.push(format!(
                        "{direction} {key} #{scene}: Chrome {expected}, 장면 {paint}, 입력 {target:?}"
                    ));
                }
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 4 * (14 * 14 * 9 + 5 * 27));
    assert!(
        mismatches.is_empty(),
        "{}/{compared}개 장면이 다릅니다.\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(12)].join("\n")
    );
}

/// 바깥 항목의 `order`는 안쪽 Flex 항목이 만든 쌓임 맥락에도 적용한다.
/// 고정 Chrome은 이 경우에만 바깥 `order`를 무시하고 문서 순서로 그린다.
#[test]
fn nested_flex_items_keep_the_outer_order_unlike_chrome() {
    let item = "flex:0 0 40px;height:40px;margin-right:-40px";
    for (order, expected) in [(1, [0, 3, 2]), (0, [0, 2, 3])] {
        let (input, nodes) = runtime_inputs(
            &[
                "display:flex;position:relative;width:40px;height:40px;align-items:flex-start;justify-content:flex-start",
                &format!("display:flex;{item};order:{order}"),
                "flex:0 0 40px;height:40px;z-index:0",
                &format!("{item};order:0;z-index:0"),
            ],
            &[None, Some(0), Some(1), Some(0)],
        );
        let painted: Vec<_> = render(&input)
            .unwrap()
            .boxes()
            .iter()
            .map(|b| b.node_id())
            .filter(|id| *id != nodes[1])
            .collect();
        assert_eq!(
            painted,
            expected.map(|index: usize| nodes[index]),
            "order:{order}"
        );
    }
}

#[test]
fn reverse_flow_reservation_failures_reject_the_scene_and_recover() {
    let (input, _) = runtime_inputs(
        &[
            "display:flex;position:relative;width:40px;height:40px;flex-direction:row-reverse",
            "flex:0 0 40px;height:40px;margin-left:-40px",
            "flex:0 0 40px;height:40px;margin-left:-40px;z-index:0",
        ],
        &[None, Some(0), Some(0)],
    );
    let build = |reserve: &mut FaultInjectingReserve| {
        build_runtime_render_snapshot_with_reserve(
            &input.document,
            input.root,
            &input.output,
            input.current,
            reserve,
        )
    };
    let mut recording = FaultInjectingReserve::recording();
    let baseline = build(&mut recording).unwrap();
    let stages = recording.stages().to_vec();
    assert!(stages.contains(&"flow paint traversal"), "{stages:?}");
    for (index, expected) in stages.into_iter().enumerate() {
        let mut reserve = FaultInjectingReserve::failing_at(index + 1);
        assert!(
            matches!(build(&mut reserve), Err(StyleRenderError::AllocationFailed { stage }) if stage == expected)
        );
        assert_eq!(build(&mut reserve).unwrap(), baseline);
    }
}
