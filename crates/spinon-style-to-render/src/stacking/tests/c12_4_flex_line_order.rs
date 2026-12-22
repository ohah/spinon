use super::c12_4_multiple_hidden::render;
use super::c12_4_visibility_hidden::{HTML, runtime_inputs_in_viewport, viewport};
use super::overflow_runtime_inputs_with_viewport;
use crate::build_runtime_render_snapshot;
use serde_json::Value;
use spinon_style::CssViewport;

const FIXTURE: &str = include_str!("../../../../../tests/fixtures/css/c12/flex-line-order.json");
const REFERENCE: &str =
    include_str!("../../../../../tests/fixtures/css/references/c12-4-flex-line-order.json");
/// 한 문서에 나란히 놓는 장면 수다.
const BATCH: usize = 64;

struct Scene {
    name: String,
    boxes: Vec<SceneBox>,
    /// 위에 보이는 순서로 자식 번호를 이어 붙인 Chrome의 값이다.
    expected: String,
}

struct SceneBox {
    parent: Option<usize>,
    style: String,
    child: Option<u64>,
}

/// 두 줄로 나뉜 Flex에서 겹친 네 항목의 순서를 고정 Chrome의 픽셀 순서와 대조한다.
#[test]
fn overlapping_items_on_wrapped_lines_match_chrome_pixel_order() {
    let (fixture, reference) = inputs();
    let text = |name: &str| fixture[name].as_str().unwrap();
    let kinds: Vec<String> = serde_json::from_value(fixture["kinds"].clone()).unwrap();
    let orders: Vec<Vec<i64>> = serde_json::from_value(fixture["orders"].clone()).unwrap();
    let mut scenes = Vec::new();
    for (flow, expected) in reference["topToBottom"].as_object().unwrap() {
        let mut expected = expected.as_str().unwrap().split(' ');
        for index in 0..kinds.len().pow(4) {
            for orders in &orders {
                let mut boxes = vec![SceneBox {
                    parent: None,
                    style: format!("{};flex-flow:{flow}", text("container")),
                    child: None,
                }];
                for (child, order) in (0..).zip(orders) {
                    let kind = &kinds[index / kinds.len().pow(3 - child) % kinds.len()];
                    let style = kind
                        .replace("{item}", text("item"))
                        .replace("{absolute}", text("absolute"));
                    boxes.push(SceneBox {
                        parent: Some(0),
                        style: format!("{style};order:{order}"),
                        child: Some(child.into()),
                    });
                }
                scenes.push(Scene {
                    name: format!("{flow} #{index} {orders:?}"),
                    boxes,
                    expected: expected.next().unwrap().to_owned(),
                });
            }
        }
        assert_eq!(expected.next(), None);
    }
    assert_eq!(scenes.len(), 6_144);
    assert_scenes(&fixture, &scenes, false);
}

/// 한 쌓임 맥락에 Flex 컨테이너가 여럿 있어도 항목은 자기 컨테이너 자리에서만 순서를 바꾼다.
#[test]
fn nested_flex_containers_reorder_only_their_own_items() {
    let (fixture, reference) = inputs();
    let nested = &fixture["nested"];
    let flows: Vec<String> = serde_json::from_value(nested["flows"].clone()).unwrap();
    let mut expected = reference["nested"].as_str().unwrap().split(' ');
    let mut scenes = Vec::new();
    for first in &flows {
        for second in &flows {
            let boxes = nested["tree"]
                .as_array()
                .unwrap()
                .iter()
                .map(|node| SceneBox {
                    parent: node["parent"].as_u64().map(|parent| parent as usize),
                    style: node["style"]
                        .as_str()
                        .unwrap()
                        .replace("{flex}", nested["flex"].as_str().unwrap())
                        .replace("{leaf}", nested["leaf"].as_str().unwrap())
                        .replace("{first}", first)
                        .replace("{second}", second),
                    child: node["child"].as_u64(),
                });
            scenes.push(Scene {
                name: format!("{first} / {second}"),
                boxes: boxes.collect(),
                expected: expected.next().unwrap().to_owned(),
            });
        }
    }
    assert_eq!((scenes.len(), expected.next()), (144, None));
    for overflow_profile in [false, true] {
        assert_scenes(nested, &scenes, overflow_profile);
    }
}

fn inputs() -> (Value, Value) {
    (
        serde_json::from_str(FIXTURE).unwrap(),
        serde_json::from_str(REFERENCE).unwrap(),
    )
}

fn assert_scenes(layout: &Value, scenes: &[Scene], overflow_profile: bool) {
    let cell = layout["cell"].as_u64().unwrap() as usize;
    let point = layout["point"].as_u64().unwrap() as f32;
    let mut mismatches = Vec::new();
    for scenes in scenes.chunks(BATCH) {
        let width = cell * scenes.len();
        let mut styles = vec![format!(
            "display:block;position:relative;width:{width}px;height:{cell}px"
        )];
        let mut parents = vec![None];
        let mut children = Vec::new();
        for (index, scene) in scenes.iter().enumerate() {
            let start = styles.len();
            for node in &scene.boxes {
                children.push(node.child.map(|child| (index, child)));
                let place = format!(";left:{}px;top:0", index * cell);
                let place = if node.parent.is_none() { &place } else { "" };
                styles.push(format!("{}{place}", node.style));
                parents.push(Some(node.parent.map_or(0, |parent| start + parent)));
            }
        }
        let styles: Vec<&str> = styles.iter().map(String::as_str).collect();
        let (width_css_px, height_css_px) = (width as f32, cell as f32);
        let (snapshot, nodes) = if overflow_profile {
            let (input, nodes) = overflow_runtime_inputs_with_viewport(
                &styles,
                &parents,
                width_css_px,
                height_css_px,
            );
            let snapshot = build_runtime_render_snapshot(
                &input.document,
                input.root,
                &input.output,
                input.current,
            );
            (snapshot.unwrap(), nodes)
        } else {
            let (input, nodes) = runtime_inputs_in_viewport(
                &styles,
                &parents,
                &vec!["div"; styles.len()],
                &vec![HTML; styles.len()],
                &[],
                CssViewport {
                    width_css_px,
                    height_css_px,
                    ..viewport()
                },
            );
            (render(&input).unwrap(), nodes)
        };
        let child = |node| {
            let index = nodes[1..].iter().position(|&other| other == node)?;
            children[index]
        };
        let mut painted = vec![String::new(); scenes.len()];
        for (scene, child) in snapshot
            .boxes()
            .iter()
            .rev()
            .filter_map(|b| child(b.node_id()))
        {
            painted[scene] += &child.to_string();
        }
        for (index, (scene, painted)) in scenes.iter().zip(painted).enumerate() {
            let target = snapshot
                .hit_test_css_point((index * cell) as f32 + point, point)
                .and_then(|b| child(b.node_id()))
                .map(|(_, child)| child.to_string());
            if painted != scene.expected || target.as_deref() != Some(&scene.expected[..1]) {
                mismatches.push(format!(
                    "{}: Chrome {}, 장면 {painted}, 입력 {target:?}",
                    scene.name, scene.expected
                ));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "{}개 불일치:\n{}",
        mismatches.len(),
        mismatches[..mismatches.len().min(12)].join("\n")
    );
}
