//! Chrome이 실제 시간으로 보낸 전환 이벤트와 이 엔진이 정한 이벤트를 견줍니다.

use super::*;
use spinon_core::{GeneratedPlace, HostNodeKind};
use spinon_style::{TransitionEvent, TransitionEventKind};
use std::collections::BTreeMap;

const CASES: &str =
    include_str!("../../../../../../../tests/fixtures/css/c24/root-html-transition-events.json");
const CHROME: &str = include_str!(
    "../../../../../../../tests/fixtures/css/references/root-html-transition-events.json"
);

/// 단계의 번호와 대상, 종류, 속성, 경과 시간, 문서에 연결되어 있는지를 나타냅니다.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    step: i64,
    target: String,
    kind: String,
    property: String,
    elapsed: f64,
    is_connected: bool,
}

impl Row {
    fn of_chrome(value: &Value) -> Self {
        let text = |index: usize| value[index].as_str().unwrap().to_owned();
        // 신뢰하는 이벤트이고 전파하며 취소할 수 있지만 그림자 나무 밖으로 나가지 않는다.
        assert_eq!(value[5], "1110");
        Self {
            step: value[0].as_i64().unwrap(),
            target: text(1),
            kind: text(2),
            property: text(3),
            elapsed: value[4].as_f64().unwrap(),
            is_connected: value[6].as_bool().unwrap(),
        }
    }

    fn of_engine(page: &Page, step: i64, event: TransitionEvent) -> Self {
        let snapshot = page.doc.snapshot();
        let (id, handle) = (1..=page.doc.node_count() as i32 + 8)
            .filter_map(|node| page.doc.handle(node))
            .filter(|handle| handle.id() == event.element)
            .find_map(|handle| {
                let HostNodeKind::Element(element) = snapshot.node(handle)?.kind() else {
                    return None;
                };
                let mut names = element.attributes().iter();
                let (_, id) = names.find(|(name, _)| name.local_name() == "id")?;
                Some((id.to_string_lossy(), handle))
            })
            .unwrap();
        let place = match event.place {
            None => "",
            Some(GeneratedPlace::Before) => "::before",
            Some(GeneratedPlace::After) => "::after",
        };
        let kind = match event.kind {
            TransitionEventKind::Run => "transitionrun",
            TransitionEventKind::Start => "transitionstart",
            TransitionEventKind::End => "transitionend",
            TransitionEventKind::Cancel => "transitioncancel",
        };
        Self {
            step,
            target: format!("{id}{place}"),
            kind: kind.to_owned(),
            property: event.property,
            elapsed: event.elapsed,
            is_connected: snapshot.is_connected(handle),
        }
    }

    /// 경과 시간을 뺀 값입니다. 취소한 시각은 Chrome의 프레임에 따라 달라집니다.
    fn without_time(&self) -> (i64, &str, &str, &str, bool) {
        (
            self.step,
            &self.target,
            &self.kind,
            &self.property,
            self.is_connected,
        )
    }
}

/// 전환마다 받은 이벤트입니다. 함께 시작한 전환끼리의 순서는 Chrome이 내부 해시로 정해서 나누어 견줍니다.
fn by_transition(rows: &[Row]) -> BTreeMap<(&str, &str), Vec<&Row>> {
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for row in rows {
        let key = (row.target.as_str(), row.property.as_str());
        groups.entry(key).or_default().push(row);
    }
    groups
}

fn ends(rows: &[Row]) -> Vec<&Row> {
    let rows = rows.iter();
    rows.filter(|row| row.kind == "transitionend").collect()
}

impl Page {
    fn remove(&mut self, id: &str) {
        let (node, handle) = self.find(id).unwrap();
        let snapshot = self.doc.snapshot();
        let Some(spinon_core::HostParent::Node(parent)) = snapshot.parent(handle) else {
            panic!("부모가 없습니다");
        };
        let parent = self.doc.external_id(parent).unwrap();
        self.doc
            .commit(&[DocumentBatchOperation::Remove { parent, node }])
            .unwrap();
    }

    fn take_events(&self, step: i64, rows: &mut Vec<Row>) {
        let events = self
            .worker
            .handle()
            .take_transition_events(self.doc.generation());
        rows.extend(
            events
                .into_iter()
                .map(|event| Row::of_engine(self, step, event)),
        );
    }
}

/// 60Hz의 프레임마다 계산하면서 사례를 실행합니다.
fn run(case: &Value) -> Vec<Row> {
    let text = |value: &Value, index: usize| value[index].as_str().unwrap().to_owned();
    let mut page = Page::open(
        case["css"].as_str().unwrap(),
        case["body"].as_str().unwrap(),
    );
    page.worker.handle().enable_transition_events();
    let steps = case["steps"].as_array().unwrap();
    let mut rows = Vec::new();
    let mut time = 0.;
    for (index, step) in steps.iter().enumerate() {
        let index = index as i64;
        let at = step["at"].as_f64().unwrap() / 1000.;
        while time < at {
            page.frame(time);
            page.take_events(index - 1, &mut rows);
            time += 1. / 60.;
        }
        time = at;
        page.frame(time);
        page.take_events(index - 1, &mut rows);
        for operation in step["set"].as_array().into_iter().flatten() {
            page.set(
                &text(operation, 0),
                &text(operation, 1),
                &text(operation, 2),
            );
        }
        for operation in step["add"].as_array().into_iter().flatten() {
            page.add(&text(operation, 0), &text(operation, 1));
        }
        for id in step["remove"].as_array().into_iter().flatten() {
            page.remove(id.as_str().unwrap());
        }
        page.change(time);
        page.take_events(index, &mut rows);
    }
    let end = case["end"].as_f64().unwrap() / 1000.;
    while time < end {
        time += 1. / 60.;
        page.frame(time);
        page.take_events(steps.len() as i64 - 1, &mut rows);
    }
    rows
}

#[test]
fn events_match_chrome() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let chrome: Value = serde_json::from_str(CHROME).unwrap();
    let mut differences = Vec::new();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = chrome["results"][name].as_array().unwrap();
        let expected: Vec<_> = expected.iter().map(Row::of_chrome).collect();
        let actual = run(case);
        let keys = |rows: Vec<&Row>| -> Vec<_> {
            rows.iter()
                .map(|row| format!("{:?}", row.without_time()))
                .collect()
        };
        if keys(ends(&actual)) != keys(ends(&expected)) {
            differences.push(format!("{name} 끝난 순서 {actual:#?} / {expected:#?}"));
            continue;
        }
        let (mine, theirs) = (by_transition(&actual), by_transition(&expected));
        if mine.keys().ne(theirs.keys()) {
            differences.push(format!(
                "{name} 전환 {:?} / {:?}",
                mine.keys(),
                theirs.keys()
            ));
            continue;
        }
        for (key, rows) in &mine {
            let other = &theirs[key];
            let is_near = rows.iter().zip(other).all(|(a, b)| {
                let tolerance = if a.kind == "transitioncancel" {
                    0.06
                } else {
                    1e-4
                };
                (a.elapsed - b.elapsed).abs() <= tolerance
            });
            if keys(rows.clone()) != keys(other.clone()) || !is_near {
                differences.push(format!("{name} {key:?} {rows:#?} / {other:#?}"));
            }
        }
    }
    assert!(differences.is_empty(), "\n{}", differences.join("\n"));
}

/// 함께 생긴 이벤트는 문서의 순서와 속성 이름을 따릅니다. 앱이 읽는 초는 CSS에 적은 값과 같습니다.
#[test]
fn simultaneous_events_follow_the_composite_order() {
    let mut page = Page::open(
        "div,div::before,div::after{opacity:1;width:10px;transition:width .2s linear,opacity .2s linear}#p::before,#p::after{content:'x'}.on,#p.on::before,#p.on::after{opacity:.5}#a.on{width:20px}",
        r#"<div id="p"><div id="a"></div><div id="b"></div></div>"#,
    );
    page.worker.handle().enable_transition_events();
    for id in ["b", "a", "p"] {
        page.set(id, "class", "on");
    }
    page.change(0.);
    let mut rows = Vec::new();
    page.take_events(0, &mut rows);
    let expected = [
        "p opacity",
        "p::before opacity",
        "p::after opacity",
        "a opacity",
        "a width",
        "b opacity",
    ];
    let started: Vec<_> = (expected.iter())
        .flat_map(|name| {
            [
                format!("{name} transitionrun"),
                format!("{name} transitionstart"),
            ]
        })
        .collect();
    let names = |rows: &[Row]| -> Vec<_> {
        rows.iter()
            .map(|row| format!("{} {} {}", row.target, row.property, row.kind))
            .collect()
    };
    assert_eq!(names(&rows), started);

    rows.clear();
    page.frame(0.1);
    page.take_events(0, &mut rows);
    assert!(rows.is_empty(), "{rows:?}");
    page.frame(0.3);
    page.take_events(0, &mut rows);
    assert_eq!(
        names(&rows),
        expected.map(|name| format!("{name} transitionend"))
    );
    assert!(rows.iter().all(|row| row.elapsed == 0.2), "{rows:?}");
}

/// 프레임이 늦어 지연과 전환이 한꺼번에 지나도 단계마다 이벤트를 보내고, 취소는 그 뒤에 보냅니다.
#[test]
fn a_late_frame_sends_every_phase_it_passed() {
    let css = "#t{opacity:1;transition:opacity .1s linear .1s,width .1s linear .2s;width:10px}#t.on{opacity:0;width:20px}#t.off{opacity:0;width:20px;transition:none}";
    for (time, expected) in [
        (1., "opacity start,opacity end,width start,width end"),
        (0.25, "opacity start,opacity end,width start,width cancel"),
        (0.15, "opacity start,opacity cancel,width cancel"),
    ] {
        let mut page = Page::open(css, r#"<div id="t"></div>"#);
        page.worker.handle().enable_transition_events();
        page.set("t", "class", "on");
        page.change(0.);
        let mut rows = Vec::new();
        page.take_events(0, &mut rows);
        assert_eq!(rows.len(), 2, "{rows:?}");
        rows.clear();
        page.set("t", "class", "off");
        page.change(time);
        page.take_events(0, &mut rows);
        let names: Vec<_> = (rows.iter())
            .map(|row| format!("{} {}", row.property, &row.kind["transition".len()..]))
            .collect();
        assert_eq!(names.join(","), expected);
    }
}

/// 프레임이 오래 오지 않아도 앞선 화면의 이벤트를 끝없이 모으지 않습니다. 한 화면의 이벤트는 자르지 않습니다.
#[test]
fn unsent_events_of_earlier_scenes_are_limited() {
    use crate::session::ua_cascade::transitions::{MAX_UNSENT_EVENTS, UnsentEvents};
    let event = TransitionEvent {
        kind: TransitionEventKind::Run,
        element: NodeId::new(1).unwrap(),
        place: None,
        property: "opacity".into(),
        elapsed: 0.,
    };
    let mut unsent = UnsentEvents::default();
    unsent.add(1, vec![event.clone()]);
    assert!(unsent.events.is_empty());
    unsent.is_enabled = true;
    unsent.add(1, vec![event.clone(); MAX_UNSENT_EVENTS]);
    unsent.add(1, vec![event.clone(); 2]);
    assert_eq!(unsent.events.len(), MAX_UNSENT_EVENTS + 2);
    unsent.add(1, vec![event.clone(); 3]);
    assert_eq!(unsent.events.len(), 3);
    // 문서를 바꾸면 이전 문서의 이벤트를 보내지 않는다.
    unsent.add(2, vec![event]);
    assert_eq!(unsent.events.len(), 1);
}
