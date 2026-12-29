use super::{RuntimeLayoutCompleted, RuntimeUaCascadeHandle};
use serde_json::{Value, json};
use spinon_core::HostNodeHandle;
use spinon_render::{CssClip, RuntimeRenderSnapshot};
use spinon_style::{
    ComputedCssOverflow, ComputedCssPosition, ComputedCssZIndex, ComputedElementStyle,
};
use std::sync::Arc;

pub(super) type SceneReader = dyn Fn() -> Option<Arc<RuntimeRenderSnapshot>> + Send + Sync;

#[derive(Clone)]
pub(crate) struct DomLayoutReader(RuntimeUaCascadeHandle);

impl std::fmt::Debug for DomLayoutReader {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt.write_str("DomLayoutReader")
    }
}

impl RuntimeUaCascadeHandle {
    pub(in crate::session) fn install_reader(&self, reader: Box<SceneReader>) -> bool {
        self.scene.set(reader).is_ok()
    }

    pub(in crate::session) fn dom_layout_reader(&self) -> DomLayoutReader {
        DomLayoutReader(self.clone())
    }
}

impl DomLayoutReader {
    pub(crate) fn read(&self, node: HostNodeHandle, document: u64, tree: u64) -> Option<Value> {
        // 제출 장면을 잡은 뒤 스타일 잠금을 별도로 시도한다. JS가 같은 작업에서 바꾼 문서도 확인한다.
        let scene = self.0.scene.get()?()?;
        let key = scene.key();
        if node.generation() != key.generation()
            || document != key.document_revision().get()
            || tree != key.render_tree_revision().get()
        {
            return None;
        }
        let (layout, cascade) = {
            let state = self.0.shared.state.try_lock().ok()?;
            let layout = state.layout_completed.as_ref()?;
            let cascade = state.completed.as_ref()?;
            if state.closing
                || state.requested != Some(cascade.key)
                || layout.key != cascade.key
                || layout
                    .render_snapshot
                    .as_ref()?
                    .key()
                    .with_scroll_state_revision(key.scroll_state_revision())
                    != key
            {
                return None;
            }
            (Arc::clone(layout), Arc::clone(cascade))
        };
        let style = cascade
            .roots
            .iter()
            .flat_map(|root| root.styles.elements.iter())
            .find(|s| s.node_id == node.id());
        Some(style.map_or(Value::Null, |s| values(&scene, &layout, s)))
    }
}

// 조상 창끼리만 겹친다. 관찰자별 여백을 적용하기 전에는 뷰포트 밖 좌표도 필요하다. 양 끝이 같으면 접촉이고 뒤집혀 있으면 분리다.
// 영역을 빈 사각형으로 정규화하면 교차 관찰자가 두 경우를 구분할 수 없다.
pub(super) fn ancestor_clip(
    scale: f32,
    clips: impl Iterator<Item = (CssClip, [i32; 2])>,
) -> Option<[Option<f64>; 4]> {
    let mut bounds: [Option<f64>; 4] = [None; 4];
    let mut limited = false;
    for (clip, offset) in clips {
        for (axis, range) in [clip.x(), clip.y()].into_iter().enumerate() {
            if let Some(range) = range {
                limited = true;
                let scroll = f64::from(offset[axis]) / f64::from(scale);
                let start = f64::from(range.min()) - scroll;
                let end = f64::from(range.max()) - scroll;
                bounds[axis] = Some(bounds[axis].map_or(start, |v| v.max(start)));
                bounds[axis + 2] = Some(bounds[axis + 2].map_or(end, |v| v.min(end)));
            }
        }
    }
    limited.then_some(bounds)
}

fn sides(edge: spinon_layout::LayoutBorder) -> [f32; 4] {
    [edge.top, edge.right, edge.bottom, edge.left]
}

fn overflow(value: ComputedCssOverflow) -> &'static str {
    match value {
        ComputedCssOverflow::Visible => "visible",
        ComputedCssOverflow::Hidden => "hidden",
        ComputedCssOverflow::Clip => "clip",
        ComputedCssOverflow::Auto => "auto",
        ComputedCssOverflow::Scroll => "scroll",
    }
}

// CSSOM에서 읽는 문자열은 계산된 키워드와 단위 없는 숫자로 제한한다.
// 커서 이미지 주소와 임의의 넘침 표식을 JS에 넘기지 않는다.
fn add_style_keywords(data: &mut Value, style: &ComputedElementStyle) {
    let border = &[
        "none", "hidden", "solid", "dotted", "dashed", "double", "groove", "ridge", "inset",
        "outset",
    ];
    let properties: &[(&str, &[&str])] = &[
        ("pointer-events", &["auto", "none"]),
        (
            "cursor",
            &[
                "auto",
                "default",
                "pointer",
                "text",
                "none",
                "wait",
                "help",
                "crosshair",
                "move",
                "progress",
                "not-allowed",
                "grab",
                "grabbing",
            ],
        ),
        ("isolation", &["auto", "isolate"]),
        ("direction", &["ltr", "rtl"]),
        (
            "writing-mode",
            &["horizontal-tb", "vertical-rl", "vertical-lr"],
        ),
        (
            "text-align",
            &["start", "end", "center", "left", "right", "justify"],
        ),
        (
            "text-transform",
            &[
                "none",
                "uppercase",
                "lowercase",
                "capitalize",
                "full-width",
                "full-size-kana",
            ],
        ),
        ("text-overflow", &["clip", "ellipsis"]),
        (
            "word-break",
            &["normal", "keep-all", "break-all", "break-word"],
        ),
        (
            "line-break",
            &["auto", "loose", "normal", "strict", "anywhere"],
        ),
        ("overflow-wrap", &["normal", "anywhere", "break-word"]),
        (
            "white-space-collapse",
            &[
                "collapse",
                "preserve",
                "preserve-breaks",
                "preserve-spaces",
                "break-spaces",
            ],
        ),
        ("text-wrap-mode", &["wrap", "nowrap"]),
        (
            "text-decoration-style",
            &["solid", "dashed", "dotted", "double", "wavy"],
        ),
        ("font-style", &["normal", "italic", "oblique"]),
        (
            "flex-direction",
            &["row", "row-reverse", "column", "column-reverse"],
        ),
        ("flex-wrap", &["nowrap", "wrap", "wrap-reverse"]),
        (
            "object-fit",
            &["fill", "contain", "cover", "none", "scale-down"],
        ),
        ("border-top-style", border),
        ("border-right-style", border),
        ("border-bottom-style", border),
        ("border-left-style", border),
    ];
    for &(name, allowed) in properties {
        if let Some(value) = style.properties.get(name)
            && allowed.contains(&value.as_str())
        {
            data[name] = json!(value);
        }
    }
    if let Some(z) = style.stacking_z_index {
        data["z-index"] = match z {
            ComputedCssZIndex::Auto => json!("auto"),
            ComputedCssZIndex::Integer(value) => json!(value.to_string()),
        };
    }
    if let Some(weight) = style
        .properties
        .get("font-weight")
        .and_then(|v| v.parse::<f32>().ok())
        && (1.0..=1000.0).contains(&weight)
    {
        data["font-weight"] = json!(weight.to_string());
    }
}

fn values(
    scene: &RuntimeRenderSnapshot,
    layout: &RuntimeLayoutCompleted,
    style: &ComputedElementStyle,
) -> Value {
    let id = style.node_id;
    let display = style.properties.get("display").map(String::as_str);
    let sizing = style.properties.get("box-sizing").map(String::as_str);
    let position = match style.layout_position {
        ComputedCssPosition::Static => "static",
        ComputedCssPosition::Relative => "relative",
        ComputedCssPosition::Absolute => "absolute",
        ComputedCssPosition::Fixed => "fixed",
        ComputedCssPosition::Sticky => "sticky",
    };
    // 문자열은 지정된 키워드만, 색과 길이는 계산된 수치만 경계 밖으로 전달한다.
    let key = scene.key();
    let viewport = scene.viewport_css_px();
    let scale = scene
        .page_scale_transform()
        .map_or(1., |t| t.physical_scale());
    // 64비트 번호를 JS 숫자로 바꾸면 다른 장면이 같은 값으로 보일 수 있다.
    let stamp = format!(
        "{}.{}.{}.{}.{}.{}.{}",
        key.generation().get(),
        key.document_revision().get(),
        key.render_tree_revision().get(),
        key.style_revision().get(),
        key.environment_revision().get(),
        key.intrinsic_size_revision().get(),
        key.scroll_state_revision().get(),
    );
    let mut data = json!({
        "stamp": stamp,
        "viewport": [viewport.width(), viewport.height()],
        "scale": scale,
        "display": display.filter(|v| matches!(*v, "none"|"contents"|"block"|"flex"|"grid"|"inline"|"list-item"|"flow-root")),
        "box-sizing": sizing.filter(|v| matches!(*v,"border-box"|"content-box")),
        "position": position,
        "font-size": style.font_size_css_px,
        "color": style.computed_color.map(|c| c.gamut_mapped_srgb),
        "background-color": style.computed_background_color.map(|c| c.gamut_mapped_srgb),
        "opacity": style.stacking_opacity.map(|o| o.value().to_string()),
        "visibility": style.properties.get("visibility").map(String::as_str)
            .filter(|v| matches!(*v, "visible"|"hidden"|"collapse")),
        "overflow-x": style.layout_overflow_x.map(overflow),
        "overflow-y": style.layout_overflow_y.map(overflow),
    });
    add_style_keywords(&mut data, style);
    if matches!(display, Some("none" | "contents")) {
        data["rect"] = json!([0, 0, 0, 0]);
        return data;
    }
    let mut items = scene.boxes().iter().filter(|b| b.node_id() == id);
    let item = items.next();
    if items.next().is_some() || style.is_atomic_inline {
        return Value::Null;
    }
    let place = scene.box_place(id);
    let rect = if let Some(item) = item {
        place.shown_box(item).frame_css_px()
    } else {
        // 면적이 없으면 칠할 상자 목록에서 빠진다. 레이아웃에는 유효한 원점이 남아 있다.
        let Some(frame) = layout
            .frames
            .iter()
            .find(|f| f.node_id == id.get() && (f.width == 0. || f.height == 0.))
        else {
            return data;
        };
        let Ok(raw) = spinon_render::CssRect::new(frame.x, frame.y, frame.width, frame.height)
        else {
            return data;
        };
        place.shown_rect(raw)
    };
    if place.map().is_none() {
        let [dx, dy] = place.scroll_px();
        let own = item.map(|b| (place.shown_box(b).clip_css_px(), [dx, dy]));
        if item.is_some_and(|b| b.rounded_clip().is_some()) {
            data["clipped"] = json!(true);
        } else if let Some(bounds) = ancestor_clip(scale, own.into_iter().chain(place.ports())) {
            data["clip"] = json!(bounds);
        }
        data["rect"] = json!([
            rect.x() - dx as f32 / scale,
            rect.y() - dy as f32 / scale,
            rect.width(),
            rect.height()
        ]);
    }
    let content = layout.used_box_edges.get(&id).map(|used| {
        let p = used.padding;
        let b = used.border;
        data["margin"] = json!(sides(used.margin));
        data["padding"] = json!(sides(p));
        data["border-width"] = json!(sides(b));
        let width = (rect.width() - p.left - p.right - b.left - b.right).max(0.);
        let height = (rect.height() - p.top - p.bottom - b.top - b.bottom).max(0.);
        data["content"] = json!([p.left, p.top, width, height]);
        [width, height]
    });
    let size = match sizing {
        Some("border-box") => Some([rect.width(), rect.height()]),
        Some("content-box") => content,
        _ => None,
    };
    if let Some([w, h]) = size {
        data["width"] = json!(w);
        data["height"] = json!(h);
    }
    data
}
