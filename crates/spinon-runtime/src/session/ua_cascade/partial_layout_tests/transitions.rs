//! Chrome에서 멈춰 놓고 읽은 전환의 값을 같은 시각의 작업 스레드 결과와 견줍니다.

use super::*;
use crate::session::ua_cascade::transitions::TransitionFrame;
use serde_json::Value;
use spinon_core::{HostNodeHandle, NodeId};
use spinon_style::ComputedElementStyle;

const CASES: &str =
    include_str!("../../../../../../tests/fixtures/css/c24/root-html-transitions.json");
const CHROME: &str =
    include_str!("../../../../../../tests/fixtures/css/references/root-html-transitions.json");

mod events;

struct Page {
    doc: HostDocumentBridge,
    worker: RuntimeUaCascadeCoordinator,
    layout: Arc<RuntimeLayoutCompleted>,
}

impl Page {
    fn open(css: &str, body: &str) -> Self {
        let html = format!(
            r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>body{{margin:0}}p{{margin:0}}{css}</style></head><body>{body}</body></html>"#
        );
        let doc = HostDocumentBridge::new_with_root_html(&html).unwrap();
        let worker =
            RuntimeUaCascadeCoordinator::new_runtime_gpu_root_html_default_render().unwrap();
        worker.handle().fix_clock(0.);
        let layout = publish(&worker, &doc, 360.);
        Self {
            doc,
            worker,
            layout,
        }
    }

    fn find(&self, id: &str) -> Option<(i32, HostNodeHandle)> {
        let snapshot = self.doc.snapshot();
        (1..=self.doc.node_count() as i32 + 8).find_map(|node| {
            let handle = self.doc.handle(node)?;
            let spinon_core::HostNodeKind::Element(element) = snapshot.node(handle)?.kind() else {
                return None;
            };
            let named = element
                .attributes()
                .iter()
                .any(|(name, value)| name.local_name() == "id" && value.to_string_lossy() == id);
            named.then_some((node, handle))
        })
    }

    fn set(&mut self, id: &str, name: &str, value: &str) {
        let (node, _) = self.find(id).unwrap();
        self.doc
            .commit(&[DocumentBatchOperation::SetAttribute {
                node,
                name: name.into(),
                value: value.encode_utf16().collect(),
            }])
            .unwrap();
    }

    fn add(&mut self, parent: &str, id: &str) {
        let (parent, _) = self.find(parent).unwrap();
        let node = self.doc.node_count() as i32 + 1;
        self.doc
            .commit(&[
                DocumentBatchOperation::CreateElement {
                    id: node,
                    namespace: "http://www.w3.org/1999/xhtml".into(),
                    name: "div".into(),
                },
                DocumentBatchOperation::SetAttribute {
                    node,
                    name: "id".into(),
                    value: id.encode_utf16().collect(),
                },
                DocumentBatchOperation::Append { parent, node },
            ])
            .unwrap();
    }

    /// 바꾼 문서를 이 시각에 계산합니다.
    fn change(&mut self, time: f64) {
        self.worker.handle().fix_clock(time);
        self.layout = publish(&self.worker, &self.doc, 360.);
    }

    /// 문서를 그대로 두고 이 시각의 프레임을 계산합니다.
    fn frame(&mut self, time: f64) -> TransitionFrame {
        let handle = self.worker.handle();
        handle.fix_clock(time);
        let frame = handle.advance_transitions(Duration::ZERO);
        let result = handle.wait_for_layout_snapshot(Duration::from_secs(8));
        assert!(result.error.is_none(), "{:?}", result.error);
        self.layout = result.completed.unwrap();
        frame
    }

    fn style(&self, key: &str) -> Option<(ComputedElementStyle, Option<[f32; 4]>)> {
        let (id, pseudo) = key.split_once("::").unwrap_or((key, ""));
        let (_, handle) = self.find(id)?;
        let node = handle.id();
        let completed = self.worker.handle().snapshot().completed.unwrap();
        let styles = &completed.roots[0].styles.elements;
        let style = styles.iter().find(|style| style.node_id == node)?;
        if pseudo == "before" {
            return Some((style.before.as_ref()?.style.clone(), None));
        }
        Some((style.clone(), self.frame_of(node)))
    }

    fn frame_of(&self, node: NodeId) -> Option<[f32; 4]> {
        let frames = self.layout.frames.iter();
        let frame = frames
            .into_iter()
            .find(|frame| frame.node_id == node.get())?;
        Some([frame.x, frame.y, frame.width, frame.height])
    }
}

/// 글자를 뺀 모양과 수를 나눕니다.
fn split(value: &str) -> (String, Vec<f64>) {
    let (mut shape, mut numbers, mut word) = (String::new(), Vec::new(), String::new());
    for character in value.chars().chain([' ']) {
        let is_exponent = character == 'e' && !word.is_empty();
        if character.is_ascii_digit() || matches!(character, '.' | '-') || is_exponent {
            word.push(character);
            continue;
        }
        if !word.is_empty() {
            match word.parse() {
                Ok(number) => {
                    numbers.push(number);
                    shape.push('#');
                }
                Err(_) => shape.push_str(&word),
            }
            word.clear();
        }
        shape.push(character);
    }
    (shape, numbers)
}

fn rgb(color: &str) -> String {
    let channels = split(color).1;
    format!("rgb({}, {}, {})", channels[0], channels[1], channels[2])
}

/// Chrome이 `getComputedStyle`로 돌려주는 모양으로 읽습니다.
fn read(style: &ComputedElementStyle, name: &str, size: [f32; 2]) -> String {
    if let Some(value) = style.properties.get(name) {
        return value.clone();
    }
    match name {
        "transform" | "matrix" => {
            let transform = style.transform.as_ref();
            let Some(map) = transform.and_then(|transform| transform.resolve_css_px(size)) else {
                return "none".to_owned();
            };
            // 상자의 가운데를 기준으로 옮긴 거리를 뺀다.
            let [a, b, c, d] = map.matrix;
            let [x, y] = size.map(|side| f64::from(side) / 2.);
            let across = map.shift[0] - x + a * x + c * y;
            let down = map.shift[1] - y + b * x + d * y;
            format!("matrix({a}, {b}, {c}, {d}, {across}, {down})")
        }
        "border-top-left-radius" => {
            // `Size2D`라는 이름에도 수가 있다.
            let radii = format!("{:?}", style.corner_radii).replace("Size2D", "");
            let radius = split(&radii).1.first().copied().unwrap_or(0.);
            format!("{radius}px")
        }
        "border-top-color" => {
            let paint = style.layout_border_paint.as_ref().unwrap();
            rgb(&format!("{:?}", paint.top))
        }
        "box-shadow" => {
            let [shadow] = style.box_shadows.as_slice() else {
                return "none".to_owned();
            };
            let [x, y] = shadow.offset;
            let (blur, spread) = (shadow.blur, shadow.spread);
            let color = format!("{:?}", shadow.color);
            let color = if color.starts_with("Opaque") {
                "rgb(0, 0, 0)".to_owned()
            } else {
                let alpha = split(&color).1.last().copied().unwrap_or(0.);
                format!("rgba(0, 0, 0, {alpha})")
            };
            format!("{color} {x}px {y}px {blur}px {spread}px")
        }
        "filter" => {
            let filters = format!("{:?}", style.color_filters).to_lowercase();
            filters.trim_matches(['[', ']']).replace(", ", " ")
        }
        "clip-path" => {
            let circle = split(&format!("{:?}", style.clip_path)).1;
            let [x, y, radius] = circle[..] else {
                return format!("{:?}", style.clip_path);
            };
            format!("circle({radius}px at {x}px {y}px)")
        }
        "outline-width" => format!("{}px", style.outline.as_ref().map_or(0., |o| o.width)),
        "outline-offset" => format!("{}px", style.outline.as_ref().map_or(0., |o| o.offset)),
        "outline-color" => match &style.outline {
            Some(outline) => rgb(&format!("{:?}", outline.color)),
            None => "rgb(255, 0, 0)".to_owned(),
        },
        _ => format!("없음 {name}"),
    }
}

/// 부모와 자식이 같은 상속 속성을 전환하면 Chrome은 프레임마다 자식의 전환을 다시 시작합니다. 중간값이 읽은 시각에
/// 따라 달라지므로 처음과 끝만 견줍니다.
const DEPENDS_ON_FRAMES: &str = "inherit-nested";

#[test]
fn transitions_match_chrome_at_the_same_time() {
    let cases: Value = serde_json::from_str(CASES).unwrap();
    let chrome: Value = serde_json::from_str(CHROME).unwrap();
    let mut differences = Vec::new();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut page = Page::open(
            case["css"].as_str().unwrap(),
            case["body"].as_str().unwrap(),
        );
        for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
            let time = step["at"].as_f64().unwrap() / 1000.;
            let text = |value: &Value, index: usize| value[index].as_str().unwrap().to_owned();
            let mut is_changed = false;
            for operation in step["set"].as_array().into_iter().flatten() {
                page.set(
                    &text(operation, 0),
                    &text(operation, 1),
                    &text(operation, 2),
                );
                is_changed = true;
            }
            for operation in step["add"].as_array().into_iter().flatten() {
                page.add(&text(operation, 0), &text(operation, 1));
                is_changed = true;
            }
            if is_changed {
                page.change(time);
            } else {
                // 엔진은 초를 f32로 읽어서 `.2s`가 3ns 늦게 끝난다. 경계에 놓인 시각은 1µs 뒤에 읽는다.
                page.frame(time + 1e-6);
            }
            let last = case["steps"].as_array().unwrap().len() - 1;
            if name == DEPENDS_ON_FRAMES && index != 0 && index != last {
                continue;
            }
            for (key, expected) in case["watch"]
                .as_array()
                .unwrap()
                .iter()
                .zip(chrome["results"][name][index].as_array().unwrap())
            {
                let key = key.as_str().unwrap();
                let (style, frame) = page.style(key).unwrap();
                let size = frame.map_or([0.; 2], |frame| [frame[2], frame[3]]);
                let at = format!("{name} {}ms {key}", step["at"]);
                if let (Some(expected), Some(actual)) = (expected[0].as_array(), frame) {
                    let expected: Vec<_> = expected.iter().map(|v| v.as_f64().unwrap()).collect();
                    if expected
                        .iter()
                        .zip(actual)
                        .any(|(a, b)| (a - f64::from(b)).abs() > 0.02)
                    {
                        differences.push(format!("{at} 상자 {actual:?} / {expected:?}"));
                    }
                }
                for (property, expected) in case["read"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .zip(expected[1].as_array().unwrap())
                {
                    let property = property.as_str().unwrap();
                    let expected = expected.as_str().unwrap();
                    if property.starts_with("outline") && style.outline.is_none() {
                        // 너비가 0이면 그리지 않으므로 다른 값도 보관하지 않는다.
                        continue;
                    }
                    let actual = read(&style, property, size);
                    let (shape, numbers) = split(&actual);
                    let (chrome_shape, chrome_numbers) = split(expected);
                    let tolerance = match property {
                        name if name.contains("color") => 1.,
                        // 그림자의 투명도는 256단계, 줄의 높이는 1/64px로 둔다. 글자의 굵기는 엔진이 1/64, Chrome이 1/4
                        // 단위로 둔다.
                        "box-shadow" => 4e-3,
                        "line-height" => 1. / 64.,
                        "font-weight" => 0.15,
                        "transform" | "matrix" => 1e-3,
                        _ => 2e-4,
                    };
                    let is_same = shape == chrome_shape
                        && numbers
                            .iter()
                            .zip(&chrome_numbers)
                            .all(|(a, b)| (a - b).abs() <= tolerance);
                    if !is_same {
                        differences.push(format!("{at} {property} {actual} / {expected}"));
                    }
                }
            }
        }
    }
    assert!(differences.is_empty(), "\n{}", differences.join("\n"));
}

const FADE: &str =
    ".t{width:100px;height:40px;opacity:0;transition:opacity 1s linear}.t.on{opacity:1}";

/// 새 값을 계산하거나 그리는 동안에도 화면에 있는 장면으로 입력과 조회를 처리합니다.
#[test]
fn scenes_of_one_transition_keep_their_document_and_layout() {
    let (resume, wait) = mpsc::channel::<()>();
    let worker = RuntimeUaCascadeCoordinator::start_worker(move |request, resources| {
        wait.recv_timeout(Duration::from_secs(8)).unwrap();
        compute_request_for_root_html_default_render(request, resources)
    })
    .unwrap();
    let html = format!(
        r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>{FADE}</style></head><body><div class="t"></div></body></html>"#
    );
    let mut doc = HostDocumentBridge::new_with_root_html(&html).unwrap();
    let node = divs(&doc)[0];
    let element = doc.handle(node).unwrap();
    let handle = worker.handle();
    let shown = Arc::new(Mutex::new(
        None::<Arc<spinon_render::RuntimeRenderSnapshot>>,
    ));
    let scene = Arc::clone(&shown);
    assert!(handle.install_reader(Box::new(move || scene.lock().unwrap().clone())));
    let show = |layout: &RuntimeLayoutCompleted| {
        let scene = layout.render_snapshot.clone().unwrap();
        *shown.lock().unwrap() = Some(Arc::new(scene.clone()));
        scene.key()
    };
    let read = |doc: &HostDocumentBridge| {
        let snapshot = doc.snapshot();
        let document = snapshot.document_revision().get();
        let tree = snapshot.render_tree_revision().get();
        let style = handle
            .dom_layout_reader()
            .read(element, document, tree, false)?;
        style["opacity"].as_str()?.parse::<f64>().ok()
    };
    handle.fix_clock(0.);
    resume.send(()).unwrap();
    publish(&worker, &doc, 360.);
    doc.commit(&[DocumentBatchOperation::SetAttribute {
        node,
        name: "class".into(),
        value: "t on".encode_utf16().collect(),
    }])
    .unwrap();
    resume.send(()).unwrap();
    let first = show(&publish(&worker, &doc, 360.));
    assert_eq!(read(&doc), Some(0.));
    assert!(handle.is_latest_scene(first));

    handle.fix_clock(0.5);
    assert_eq!(
        handle.advance_transitions(Duration::ZERO),
        TransitionFrame::Requested
    );
    // 계산 중에 온 프레임은 새 요청을 만들지 않는다.
    assert_eq!(
        handle.advance_transitions(Duration::ZERO),
        TransitionFrame::Waiting
    );
    assert!(handle.document_for_scene(first).is_some());
    assert!(!handle.is_latest_scene(first));
    assert_eq!(read(&doc), Some(0.));
    resume.send(()).unwrap();
    let layout = handle.wait_for_layout_snapshot(Duration::from_secs(8));
    // 계산을 마쳤지만 아직 그리지 않았다.
    assert!(handle.document_for_scene(first).is_some());
    assert_eq!(read(&doc), Some(0.));
    let second = show(&layout.completed.unwrap());
    assert!(handle.is_latest_scene(second));
    assert_eq!(read(&doc), Some(0.5));

    doc.commit(&[DocumentBatchOperation::SetAttribute {
        node,
        name: "class".into(),
        value: "t".encode_utf16().collect(),
    }])
    .unwrap();
    resume.send(()).unwrap();
    publish(&worker, &doc, 360.);
    assert!(handle.document_for_scene(second).is_none());
    assert_eq!(read(&doc), None);
}

/// 게시하지 않은 계산은 화면에 나온 적이 없으므로 전환의 출발점이 되지 않습니다.
#[test]
fn an_unpublished_style_is_not_the_start_of_a_transition() {
    let (started, seen) = mpsc::channel();
    let (resume, wait) = mpsc::channel::<()>();
    let worker = RuntimeUaCascadeCoordinator::start_worker(move |request, resources| {
        let result = compute_request_for_root_html_default_render(request, resources);
        started.send(()).unwrap();
        wait.recv_timeout(Duration::from_secs(8)).unwrap();
        result
    })
    .unwrap();
    let html = format!(
        r#"<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>{FADE}</style></head><body><div class="t"></div></body></html>"#
    );
    let mut doc = HostDocumentBridge::new_with_root_html(&html).unwrap();
    let node = divs(&doc)[0];
    let handle = worker.handle();
    handle.fix_clock(0.);
    resume.send(()).unwrap();
    publish(&worker, &doc, 360.);
    seen.recv().unwrap();
    let mut set = |class: &str| {
        doc.commit(&[DocumentBatchOperation::SetAttribute {
            node,
            name: "class".into(),
            value: class.encode_utf16().collect(),
        }])
        .unwrap();
        handle
            .register_document_snapshot(Arc::new(doc.snapshot()))
            .unwrap();
    };
    // 불투명한 스타일을 계산하는 사이에 원래대로 되돌린다.
    set("t on");
    seen.recv().unwrap();
    set("t");
    resume.send(()).unwrap();
    resume.send(()).unwrap();
    let layout = handle.wait_for_layout_snapshot(Duration::from_secs(8));
    assert!(layout.error.is_none());
    let work = handle.transition_work();
    assert!(!work.is_animating && !work.has_events, "{work:?}");
}

/// JS로 넘기는 조회 결과는 UTF-16 2,048단위까지입니다. 전환의 중간값은 소수 자리가 길어집니다.
#[test]
fn long_fractions_of_a_transition_fit_the_script_reply() {
    let mut page = Page::open(
        "#t{width:100px;height:40px;transition:all 1s linear}#t.on{width:211.7px;height:97.3px;margin:13.1px 17.3px 19.7px 23.9px;padding:3.3px 5.7px 7.1px 11.3px;border:7.7px solid rgba(1,2,3,.3);color:rgba(9,87,210,.37);background-color:rgba(210,87,9,.73);opacity:.37;font-size:23.7px;letter-spacing:1.3px}",
        r#"<div id="t"></div>"#,
    );
    let (_, element) = page.find("t").unwrap();
    page.set("t", "class", "on");
    page.change(0.);
    page.frame(0.618_033_9);
    let scene = Arc::new(page.layout.render_snapshot.clone().unwrap());
    let handle = page.worker.handle();
    assert!(handle.install_reader(Box::new(move || Some(Arc::clone(&scene)))));
    let snapshot = page.doc.snapshot();
    let style = handle
        .dom_layout_reader()
        .read(
            element,
            snapshot.document_revision().get(),
            snapshot.render_tree_revision().get(),
            false,
        )
        .unwrap();
    let length = style.to_string().encode_utf16().count();
    assert!(length < 1800, "{length} {style}");
}

/// 문서를 한 번 바꾼 때와 전환의 프레임 하나를 계산하는 시간입니다.
#[test]
#[ignore = "릴리스 빌드로 직접 실행하는 측정"]
fn measure_transition_frames() {
    for rows in [12, 50, 250] {
        let css = ".c{display:flex;padding:4px 8px;transition:opacity 1s linear}.c>div{width:20px;height:20px;background:#48c}.on .c{opacity:.5}";
        let row = r#"<div class="c"><div></div><div></div><div></div></div>"#;
        let mut page = Page::open(css, &format!(r#"<div id="t">{}</div>"#, row.repeat(rows)));
        let (mut changes, mut frames) = (Vec::new(), Vec::new());
        for round in 0..12 {
            let start = f64::from(round) * 2.;
            page.set("t", "class", if round % 2 == 0 { "on" } else { "" });
            let started = Instant::now();
            page.change(start);
            changes.push(elapsed_microseconds(started));
            for step in 1..6 {
                let started = Instant::now();
                let frame = page.frame(start + f64::from(step) * 0.1);
                assert_eq!(frame, TransitionFrame::Requested);
                frames.push(elapsed_microseconds(started));
            }
        }
        changes.sort_unstable();
        frames.sort_unstable();
        eprintln!(
            "요소 {} 변경 중앙값 {}us 프레임 중앙값 {}us 최대 {}us",
            rows * 4 + 1,
            changes[changes.len() / 2],
            frames[frames.len() / 2],
            frames[frames.len() - 1]
        );
    }
}
