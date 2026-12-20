use serde_json::Value;

use super::{
    BTreeMap, ERR_LAYOUT, NodeId, RuntimeGpuHost, RuntimeRenderSnapshot, StickyScene, frame,
    sticky_fixture_node_ids, transition,
};

const CHROME: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-descendants.json");

const SIBLINGS: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-siblings.json");

const BOTTOM: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-bottom.json");

const LEFT: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-left.json");
const RIGHT: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-right.json");

const NESTED: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-nested.json");

const SCROLLER: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-scroller.json");

const INNER: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-inner.json");

const MULTI: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-multi.json");

const PERCENT: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-percent.json");

const NEGATIVE: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-negative.json");

const EDGES: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-box-edges.json");

type Failure = (i32, String);

fn invalid() -> Failure {
    (
        ERR_LAYOUT,
        "C12.5 sticky 비교 자료가 유효하지 않습니다".to_owned(),
    )
}

fn number(value: &Value) -> Result<f32, Failure> {
    value
        .as_f64()
        .map(|v| v as f32)
        .filter(|v| v.is_finite())
        .ok_or_else(invalid)
}

#[derive(Clone, Copy)]
enum Axes {
    Vertical,
    Both,
    Scroller,
}

impl Axes {
    fn requests(
        self,
        state: &Value,
        ids: &BTreeMap<String, NodeId>,
    ) -> Result<Vec<(NodeId, f32, f32)>, Failure> {
        let [a, b, s, t] = self.offsets(state)?;
        let owner = |name: &str| ids.get(name).copied().ok_or_else(invalid);
        let mut requests = vec![(owner("outer")?, a, b), (owner("inner")?, s, t)];
        if matches!(self, Self::Scroller) {
            let [x, y] = state["child"].as_array().ok_or_else(invalid)?.as_slice() else {
                return Err(invalid());
            };
            requests.push((owner("child")?, number(x)?, number(y)?));
        }
        Ok(requests)
    }

    fn offsets(self, state: &Value) -> Result<[f32; 4], Failure> {
        if state.get("child").is_some() != matches!(self, Self::Scroller) {
            return Err(invalid());
        }
        match self {
            Self::Vertical | Self::Scroller if state.get("offsets").is_none() => {
                Ok([0., number(&state["outer"])?, 0., number(&state["inner"])?])
            }
            Self::Both if state.get("outer").is_none() && state.get("inner").is_none() => {
                let [a, b, s, t] = state["offsets"].as_array().ok_or_else(invalid)?.as_slice()
                else {
                    return Err(invalid());
                };
                Ok([number(a)?, number(b)?, number(s)?, number(t)?])
            }
            _ => Err(invalid()),
        }
    }
}

impl RuntimeGpuHost {
    pub(super) fn c125_descendants(&self, timeout: u64) -> Result<RuntimeRenderSnapshot, Failure> {
        self.compare_sticky_scene(
            timeout,
            "globalThis.spinonC125AddDescendants();",
            CHROME,
            &["child", "grandchild", "sibling"],
            (14, 9, 7),
            Axes::Vertical,
        )
    }

    pub(super) fn c125_scene_with_descendants(
        &self,
        scene: StickyScene,
        descendants: RuntimeRenderSnapshot,
        timeout: u64,
    ) -> Result<RuntimeRenderSnapshot, Failure> {
        let extra = &["child", "grandchild", "sibling"][..];
        let (script, reference, nodes, counts, axes) = match scene {
            StickyScene::Base => return Err(invalid()),
            StickyScene::Descendants => return Ok(descendants),
            StickyScene::Siblings => (
                "globalThis.spinonC125AddStickySibling();",
                SIBLINGS,
                &["child", "grandchild", "sibling", "second", "second-child"][..],
                (17, 10, 9),
                Axes::Vertical,
            ),
            StickyScene::Bottom => (
                "globalThis.spinonC125SetBottom();",
                BOTTOM,
                &["child", "grandchild", "sibling", "spacer"][..],
                (14, 9, 8),
                Axes::Vertical,
            ),
            StickyScene::Left => (
                "globalThis.spinonC125SetLeft();",
                LEFT,
                extra,
                (16, 15, 7),
                Axes::Both,
            ),
            StickyScene::Right => (
                "globalThis.spinonC125SetRight();",
                RIGHT,
                extra,
                (16, 15, 7),
                Axes::Both,
            ),
            StickyScene::Multi => (
                "globalThis.spinonC125SetMulti();",
                MULTI,
                &["child", "grandchild", "sibling", "spacer"][..],
                (27, 32, 8),
                Axes::Both,
            ),
            StickyScene::Percent => (
                "globalThis.spinonC125SetPercent();",
                PERCENT,
                &["child", "grandchild", "sibling", "spacer"][..],
                (27, 32, 8),
                Axes::Both,
            ),
            StickyScene::Negative => (
                "globalThis.spinonC125SetNegative();",
                NEGATIVE,
                &["child", "grandchild", "sibling", "spacer"][..],
                (27, 32, 8),
                Axes::Both,
            ),
            StickyScene::Edges => (
                "globalThis.spinonC125SetEdges();",
                EDGES,
                &["child", "grandchild", "sibling", "spacer"][..],
                (27, 32, 8),
                Axes::Both,
            ),
            StickyScene::Inner => (
                "globalThis.spinonC125SetInner();",
                INNER,
                &["child", "grandchild", "sibling", "pin", "mark", "tail"][..],
                (27, 28, 10),
                Axes::Scroller,
            ),
            StickyScene::Scroller => (
                "globalThis.spinonC125SetScroller();",
                SCROLLER,
                extra,
                (23, 24, 7),
                Axes::Scroller,
            ),
            StickyScene::Nested => (
                "globalThis.spinonC125SetNested();",
                NESTED,
                extra,
                (23, 18, 7),
                Axes::Vertical,
            ),
        };
        self.compare_sticky_scene(timeout, script, reference, nodes, counts, axes)
    }

    fn compare_sticky_scene(
        &self,
        timeout: u64,
        script: &str,
        chrome: &str,
        extra: &[&str],
        counts: (usize, usize, usize),
        axes: Axes,
    ) -> Result<RuntimeRenderSnapshot, Failure> {
        let report = self.eval(script, timeout)?;
        if !report.contains("layout=ready") {
            return Err((
                ERR_LAYOUT,
                format!("C12.5 sticky 추가 후 레이아웃 실패: {report}"),
            ));
        }
        let document = self
            .session
            .snapshot_document_for_c14_1_fixture()
            .map_err(|error| (ERR_LAYOUT, format!("C12.5 sticky 문서 조회 실패: {error}")))?;
        let ids = sticky_fixture_node_ids(&document, extra)?;
        let mut scene = self.c13_2_current_snapshot()?;
        let reference: Value = serde_json::from_str(chrome).map_err(|_| invalid())?;
        let states = reference["states"].as_array().ok_or_else(invalid)?;
        let points = reference["points"].as_array().ok_or_else(invalid)?;
        if (states.len(), points.len()) != (counts.0, counts.1) {
            return Err(invalid());
        }
        for (index, state) in states.iter().enumerate() {
            let requests = axes.requests(state, &ids)?;
            scene = transition(&scene, &requests)?;
            for (owner, x, y) in requests {
                let actual = super::scroll_owner(&scene, owner).ok_or_else(invalid)?;
                if actual.offset_x_css_px() != x || actual.offset_y_css_px() != y {
                    return Err((
                        ERR_LAYOUT,
                        format!(
                            "C12.5 상태 {index} 스크롤 {owner} 실제 ({}, {}), 예상 ({x}, {y})",
                            actual.offset_x_css_px(),
                            actual.offset_y_css_px()
                        ),
                    ));
                }
            }
            compare(index, &scene, &ids, state, points, counts.2)?;
        }
        Ok(scene)
    }
}

fn compare(
    index: usize,
    scene: &RuntimeRenderSnapshot,
    ids: &BTreeMap<String, NodeId>,
    state: &Value,
    points: &[Value],
    frame_count: usize,
) -> Result<(), Failure> {
    let frames = state["frames"].as_object().ok_or_else(invalid)?;
    if frames.len() != frame_count
        || state["hits"].as_array().ok_or_else(invalid)?.len() != points.len()
    {
        return Err(invalid());
    }
    for (name, expected) in frames {
        let rect = frame(scene, *ids.get(name).ok_or_else(invalid)?)?;
        for (axis, actual) in [rect.x(), rect.y(), rect.width(), rect.height()]
            .into_iter()
            .enumerate()
        {
            if !actual.is_finite() || (actual - number(&expected[axis])?).abs() > 0.5 {
                return Err((
                    ERR_LAYOUT,
                    format!("C12.5 상태 {index} {name} 영역 {rect:?}, 예상 {expected}"),
                ));
            }
        }
    }
    for (i, point) in points.iter().enumerate() {
        let target = state["hits"][i].as_str().ok_or_else(invalid)?;
        let expected = ids.get(target).copied().ok_or_else(invalid)?;
        let actual = scene
            .hit_test_css_point(number(&point[0])?, number(&point[1])?)
            .map(|hit| hit.node_id());
        if actual != Some(expected) {
            return Err((
                ERR_LAYOUT,
                format!("C12.5 상태 {index} {point} 입력 {actual:?}, 예상 {target}"),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Axes, BTreeMap, LEFT, NodeId, RIGHT, SCROLLER};
    use serde_json::{Value, json};

    #[test]
    fn horizontal_offsets_require_both_owners_and_unambiguous_axes() {
        for sample in [
            json!({}),
            json!({"outer":0,"inner":112}),
            json!({"offsets":[0,0,112]}),
            json!({"offsets":[0,0,112,0,0]}),
            json!({"offsets":[0,0,"112",0]}),
            json!({"offsets":[0,0,112,0],"outer":0}),
            json!({"offsets":[0,0,1e100,0]}),
        ] {
            assert!(Axes::Both.offsets(&sample).is_err());
        }
        for (reference, x) in [(LEFT, 112.), (RIGHT, 140.)] {
            let data: Value = serde_json::from_str(reference).unwrap();
            for state in data["states"].as_array().unwrap() {
                assert!(Axes::Vertical.offsets(state).is_err());
            }
            assert_eq!(
                Axes::Both.offsets(&data["states"][7]).unwrap(),
                [16., 10., x, 12.]
            );
            assert_eq!(
                Axes::Both.offsets(&data["states"][15]).unwrap(),
                [0., 0., x, 0.]
            );
        }
    }

    #[test]
    fn scroller_requires_a_child_and_two_finite_offsets() {
        let node = |n| NodeId::new(n).unwrap();
        let mut ids = BTreeMap::from([
            ("outer".into(), node(1)),
            ("inner".into(), node(2)),
            ("child".into(), node(3)),
        ]);
        let reference: Value = serde_json::from_str(SCROLLER).unwrap();
        let state = &reference["states"][22];
        assert_eq!(
            Axes::Scroller.requests(state, &ids).unwrap(),
            [(node(1), 0., 0.), (node(2), 0., 96.), (node(3), 36., 10.)]
        );
        assert!(Axes::Vertical.requests(state, &ids).is_err());
        for bad in [
            json!(null),
            json!([0]),
            json!([0, 0, 1]),
            json!([0, 1e100]),
            json!(["1", 0]),
        ] {
            let mut sample = state.clone();
            sample["child"] = bad;
            assert!(Axes::Scroller.requests(&sample, &ids).is_err());
        }
        ids.remove("child");
        assert!(Axes::Scroller.requests(state, &ids).is_err());
    }
}
