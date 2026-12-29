use serde_json::{Value, json};
use spinon_layout::{LayoutBorder, LayoutUsedBoxEdges};
use spinon_render::CssRect;
use spinon_style::{
    ComputedCssOverflow, ComputedCssPosition, ComputedCssVisibility, ComputedCssZIndex,
    ComputedElementStyle,
};

fn sides(e: LayoutBorder) -> [f32; 4] {
    [e.top, e.right, e.bottom, e.left]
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

// 임의 문자열과 작성자가 쓴 CSS를 전달하지 않는다. 지원하는 계산값만 골라 보낸다.
pub(super) fn details(
    style: &ComputedElementStyle,
    size: Option<CssRect>,
    edges: Option<&LayoutUsedBoxEdges>,
) -> Value {
    let model = size.zip(edges).map(|(rect, used)| {
        json!([
            [rect.width(), rect.height()],
            sides(used.margin),
            sides(used.border),
            sides(used.padding),
        ])
    });
    let position = match style.layout_position {
        ComputedCssPosition::Static => "static",
        ComputedCssPosition::Relative => "relative",
        ComputedCssPosition::Absolute => "absolute",
        ComputedCssPosition::Fixed => "fixed",
        ComputedCssPosition::Sticky => "sticky",
    };
    let visibility = style.stacking_visibility.map(|v| match v {
        ComputedCssVisibility::Visible => "visible",
        ComputedCssVisibility::Hidden => "hidden",
        ComputedCssVisibility::Collapse => "collapse",
    });
    let z = style.stacking_z_index.map(|z| match z {
        ComputedCssZIndex::Auto => json!("auto"),
        ComputedCssZIndex::Integer(i) => json!(i),
    });
    let keyword = |name: &str, allowed: &[&str]| {
        style
            .properties
            .get(name)
            .map(String::as_str)
            .filter(|value| allowed.contains(value))
    };
    let mut codes: Vec<Value> = ComputedElementStyle::CSSOM_KEYWORDS
        .iter()
        .map(|&(name, allowed)| {
            let value = style.properties.get(name).map(String::as_str);
            json!(allowed.iter().position(|&v| Some(v) == value))
        })
        .collect();
    codes.push(json!(style.cssom_font_weight()));
    json!([
        model,
        style.font_size_css_px,
        style.computed_color.map(|c| c.gamut_mapped_srgb),
        keyword(
            "display",
            &[
                "none",
                "contents",
                "block",
                "inline",
                "inline-block",
                "flex",
                "inline-flex",
                "grid",
                "inline-grid",
                "list-item",
                "flow-root"
            ]
        ),
        keyword("box-sizing", &["border-box", "content-box"]),
        position,
        style.stacking_opacity.map(|opacity| opacity.value()),
        visibility,
        style.layout_overflow_x.map(overflow),
        style.layout_overflow_y.map(overflow),
        z,
        style.cssom_pointer_events(),
        null,
        codes,
    ])
}
