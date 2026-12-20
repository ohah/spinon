use serde_json::Value;

use super::{
    BTreeMap, ERR_LAYOUT, NodeId, RuntimeGpuHost, RuntimeRenderSnapshot, frame,
    sticky_fixture_node_ids, transition,
};

const CHROME: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-descendants.json");

const SIBLINGS: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-siblings.json");

const BOTTOM: &str =
    include_str!("../../../../../../tests/fixtures/css/references/c12-5-sticky-bottom.json");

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

impl RuntimeGpuHost {
    pub(super) fn c125_descendants(&self, timeout: u64) -> Result<RuntimeRenderSnapshot, Failure> {
        self.compare_sticky_scene(
            timeout,
            "globalThis.spinonC125AddDescendants();",
            CHROME,
            &["child", "grandchild", "sibling"],
            (14, 9, 7),
        )
    }

    pub(super) fn c125_siblings(&self, timeout: u64) -> Result<RuntimeRenderSnapshot, Failure> {
        self.compare_sticky_scene(
            timeout,
            "globalThis.spinonC125AddStickySibling();",
            SIBLINGS,
            &["child", "grandchild", "sibling", "second", "second-child"],
            (17, 10, 9),
        )
    }

    pub(super) fn c125_bottom(&self, timeout: u64) -> Result<RuntimeRenderSnapshot, Failure> {
        self.compare_sticky_scene(
            timeout,
            "globalThis.spinonC125SetBottom();",
            BOTTOM,
            &["child", "grandchild", "sibling", "spacer"],
            (14, 9, 8),
        )
    }

    fn compare_sticky_scene(
        &self,
        timeout: u64,
        script: &str,
        chrome: &str,
        extra: &[&str],
        counts: (usize, usize, usize),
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
            scene = transition(
                &scene,
                &[
                    (ids["outer"], 0., number(&state["outer"])?),
                    (ids["inner"], 0., number(&state["inner"])?),
                ],
            )?;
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
