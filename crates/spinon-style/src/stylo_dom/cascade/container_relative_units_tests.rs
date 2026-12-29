use std::sync::Arc;

use super::{
    CssCascadeError, CssViewport, compute_runtime_flex_custom_properties_cascade_with_stylesheets,
};
use crate::{CssOrigin, StylesheetSource, StyloDocumentView};
use spinon_core::{
    AttributeName, DocumentChangeBatch, DocumentOperation, HostDocument, HostNodeHandle,
    HostParent, OwnerId,
};

const HTML: &str = "http://www.w3.org/1999/xhtml";
const CONTAINER_UNITS: &[&str] = &["cqw", "cqh", "cqi", "cqb", "cqmin", "cqmax"];

fn view(style: Option<&str>) -> (Arc<spinon_core::HostDocumentSnapshot>, HostNodeHandle) {
    let mut document = HostDocument::new().unwrap();
    let root = document.reserve_node_handle().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(6066).unwrap(), document.document_revision());
    batch
        .push(DocumentOperation::CreateElement {
            node: root,
            namespace: HTML.to_owned(),
            local_name: "div".to_owned(),
        })
        .push(DocumentOperation::SetAttribute {
            node: root,
            name: AttributeName::new(None, "id").unwrap(),
            value: "mount".into(),
        });
    if let Some(style) = style {
        batch.push(DocumentOperation::SetAttribute {
            node: root,
            name: AttributeName::new(None, "style").unwrap(),
            value: style.into(),
        });
    }
    batch.push(DocumentOperation::InsertBefore {
        parent: HostParent::Root,
        node: root,
        before: None,
    });
    document.commit(batch).unwrap();
    (Arc::new(document.snapshot()), root)
}

fn stylesheet(css: &str) -> StylesheetSource {
    StylesheetSource {
        id: "c06-6-container-unit-gate".to_owned(),
        base_url: "https://spinon.invalid/c06/container-units.css".to_owned(),
        origin: CssOrigin::Author,
        css: css.to_owned(),
    }
}

#[test]
fn every_container_relative_unit_fails_closed_in_stylesheets() {
    for unit in CONTAINER_UNITS {
        let (snapshot, root) = view(None);
        let stylo = StyloDocumentView::new_html_runtime_mount_shared(snapshot, root).unwrap();
        let error = compute_runtime_flex_custom_properties_cascade_with_stylesheets(
            &stylo,
            &[stylesheet(&format!("#mount {{ width: 1{unit}; }}"))],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .unwrap_err();
        assert!(
            matches!(&error, CssCascadeError::UnsupportedContainerRelativeUnit { unit: found, node: None, .. } if found.as_str() == *unit),
            "{unit} must be rejected before Stylo's viewport fallback: {error}"
        );
    }
}

#[test]
fn container_units_in_inline_custom_properties_and_fallbacks_fail_closed() {
    for style in [
        "--size: 2cqw; width: var(--size)",
        "width: var(--missing, 2cqh)",
        "--size: 2C\\71W; width: var(--size)",
    ] {
        let (snapshot, root) = view(Some(style));
        let stylo = StyloDocumentView::new_html_runtime_mount_shared(snapshot, root).unwrap();
        let error = compute_runtime_flex_custom_properties_cascade_with_stylesheets(
            &stylo,
            &[],
            CssViewport::C04_FIXTURE,
            Default::default(),
        )
        .unwrap_err();
        assert!(
            matches!(
                &error,
                CssCascadeError::UnsupportedContainerRelativeUnit { node: Some(_), .. }
            ),
            "inline CSS must reject container unit `{style}`: {error}"
        );
    }
}

#[test]
fn container_unit_lookalikes_in_comments_and_strings_do_not_fail_closed() {
    let (snapshot, root) = view(Some(r#"--label: "1cqw"; width: 10px"#));
    let stylo = StyloDocumentView::new_html_runtime_mount_shared(snapshot, root).unwrap();
    let result = compute_runtime_flex_custom_properties_cascade_with_stylesheets(
        &stylo,
        &[stylesheet(
            "/* 2cqh */ #mount { height: 20px; --label: '3cqi'; }",
        )],
        CssViewport::C04_FIXTURE,
        Default::default(),
    );
    assert!(
        result.is_ok(),
        "comments/strings are not unit tokens: {result:?}"
    );
}

fn nested() -> (StyloDocumentView, spinon_core::NodeId) {
    let mut document = HostDocument::new().unwrap();
    let root = document.reserve_node_handle().unwrap();
    let outer = document.reserve_node_handle().unwrap();
    let inner = document.reserve_node_handle().unwrap();
    let target = document.reserve_node_handle().unwrap();
    let mut batch =
        DocumentChangeBatch::new(OwnerId::new(21).unwrap(), document.document_revision());
    for (node, parent, name) in [
        (root, HostParent::Root, "root"),
        (outer, HostParent::Node(root), "outer"),
        (inner, HostParent::Node(outer), "inner"),
        (target, HostParent::Node(inner), "target"),
    ] {
        batch.push(DocumentOperation::CreateElement {
            node,
            namespace: HTML.to_owned(),
            local_name: "div".to_owned(),
        });
        batch.push(DocumentOperation::SetAttribute {
            node,
            name: AttributeName::new(None, "id").unwrap(),
            value: name.into(),
        });
        batch.push(DocumentOperation::InsertBefore {
            parent,
            node,
            before: None,
        });
    }
    document.commit(batch).unwrap();
    (
        StyloDocumentView::new_html_fragment_child_shared(Arc::new(document.snapshot()), root)
            .unwrap(),
        target.id(),
    )
}

fn layout(
    view: &StyloDocumentView,
    target: spinon_core::NodeId,
    css: &str,
) -> Result<super::ComputedLayoutDimensions, CssCascadeError> {
    let style = super::compute_runtime_root_html_text_paint_cascade_with_stylesheets(
        view,
        &[stylesheet(css)],
        CssViewport {
            width_css_px: 400.,
            height_css_px: 640.,
            ..CssViewport::C04_FIXTURE
        },
        Default::default(),
    )?;
    Ok(style
        .elements
        .iter()
        .find(|item| item.node_id == target)
        .unwrap()
        .layout_dimensions)
}

const NESTED: &str = "
    div {display:block;box-sizing:content-box;}
    #outer {container:card / size;width:240px;height:160px;padding:10px}
    #inner {container-type:inline-size;width:120px;height:80px}
";

#[test]
fn container_units_choose_the_nearest_axis_in_the_same_cascade() {
    use super::ComputedCssDimension::LengthPx;
    let (view, id) = nested();
    for (unit, size) in [
        ("cqw", 60.),
        ("cqh", 80.),
        ("cqi", 60.),
        ("cqb", 80.),
        ("cqmin", 60.),
        ("cqmax", 80.),
    ] {
        let css = format!("{NESTED} #target {{width:50{unit};height:10px}}");
        let result = layout(&view, id, &css).unwrap();
        assert_eq!(result.width, LengthPx(size), "{unit}");
    }
}

#[test]
fn container_rules_select_names_axes_and_exact_boundary() {
    use super::ComputedCssDimension::LengthPx;
    let (view, id) = nested();
    let css = format!(
        "{NESTED}
        #target {{ width:1px;height:2px }}
        @container card (width >= 240px) {{ #target {{ width:45px }} }}
        @container (height:160px) {{ #target {{ height:32px }} }}
        @container (width > 120px) {{ #target {{ width:100px }} }}
        @container missing (width:120px) {{ #target {{ width:101px }} }}
    "
    );
    let actual = layout(&view, id, &css).unwrap();
    assert_eq!(actual.width, LengthPx(45.));
    assert_eq!(actual.height, LengthPx(32.));
    let next = layout(&view, id, &css.replace("width:240px", "width:239px")).unwrap();
    assert_eq!(next.width, LengthPx(1.));
    assert_eq!(layout(&view, id, &css).unwrap().width, actual.width);
}

#[test]
fn container_absent_axis_uses_small_viewport_but_condition_does_not_match() {
    use super::ComputedCssDimension::LengthPx;
    let (view, id) = nested();
    let result = layout(
        &view,
        id,
        "
        #inner{display:block;container-type:inline-size;width:120px}
        #target{width:50cqi;height:10cqh}
        @container(height >= 1px){#target{height:80px}}
    ",
    )
    .unwrap();
    assert_eq!(result.width, LengthPx(60.));
    assert_eq!(result.height, LengthPx(64.));
    let next = layout(&view, id, "#target{width:50cqmin;height:25cqmax}").unwrap();
    assert_eq!(next.width, LengthPx(200.));
    assert_eq!(next.height, LengthPx(160.));
}

#[test]
fn container_failed_or_hidden_ancestor_does_not_leave_stale_data() {
    let (view, id) = nested();
    let ok = format!("{NESTED} #target {{width:50cqw}}");
    for bad in [
        "#outer {width:auto}",
        "#outer {width:50%}",
        "#outer {max-width:75%}",
        "#outer {height:auto;aspect-ratio:2}",
        "#outer {box-sizing:border-box;padding-left:2%}",
        "#outer {display:flex}",
        "@container style(--active: true) { #target {width:40px} }",
    ] {
        assert!(layout(&view, id, &format!("{ok} {bad}")).is_err(), "{bad}");
        assert_eq!(
            layout(&view, id, &ok).unwrap().width,
            super::ComputedCssDimension::LengthPx(60.)
        );
    }
    layout(&view, id, &format!("{ok} #outer {{display:none}}")).unwrap();
    assert_eq!(
        layout(&view, id, &ok).unwrap().width,
        super::ComputedCssDimension::LengthPx(60.)
    );
}

#[test]
fn container_relative_math_variable_and_nested_own_width_are_resolved() {
    let (view, id) = nested();
    let css = format!(
        "{NESTED} #inner {{width:50cqw}} #target {{--s:20cqmin;width:calc(var(--s) + 4px);height:10cqmax}}"
    );
    let actual = layout(&view, id, &css).unwrap();
    assert_eq!(actual.width, super::ComputedCssDimension::LengthPx(28.));
    assert_eq!(actual.height, super::ComputedCssDimension::LengthPx(16.));
}

#[test]
fn container_style_property_is_limited_to_the_root_html_parser() {
    let (snapshot, root) = view(Some("display:block;container-type:inline-size;width:10cqi"));
    let tree = StyloDocumentView::new_root_html_shared(snapshot, root).unwrap();
    let result = layout(&tree, root.id(), "").unwrap();
    assert_eq!(result.width, super::ComputedCssDimension::LengthPx(40.));
    let _guard = super::acquire_standard_stylo_preferences();
    assert!(!stylo_static_prefs::pref!(
        "layout.container-queries.enabled"
    ));
}

#[test]
fn container_only_applies_active_nested_rules_and_rejects_an_unsupported_result() {
    let (view, id) = nested();
    for (width, expected) in [(240, true), (241, false)] {
        let css = format!(
            "{NESTED} @container card (min-width:{width}px) {{#target{{filter:blur(1px)}}}}"
        );
        assert_eq!(layout(&view, id, &css).is_err(), expected);
    }
}

#[test]
fn query_box_applies_limits_before_border_and_padding() {
    use super::ComputedCssDimension::LengthPx;
    let (view, id) = nested();
    for (extra, width, height) in [
        ("min-width:180px;max-width:140px;max-height:72px", 160., 52.),
        ("width:50%;height:50%;padding:5%;border:0", 96., 56.),
        (
            "width:240px;max-width:75%;min-height:60%;height:20px",
            160.,
            76.,
        ),
        ("width:10px;height:10px", 0., 0.),
        (
            "box-sizing:content-box;max-width:99px;min-height:95px",
            99.,
            95.,
        ),
        ("border-style:none", 104., 64.),
    ] {
        let css = format!(
            "{NESTED} #inner{{container-type:size;box-sizing:border-box;padding:8px;border:2px solid red;{extra}}} #target{{width:100cqw;height:100cqh}}"
        );
        let actual = layout(&view, id, &css).unwrap();
        assert_eq!(actual.width, LengthPx(width), "{extra}");
        assert_eq!(actual.height, LengthPx(height), "{extra}");
    }
}

#[test]
fn query_box_auto_width_uses_only_the_immediate_containing_block() {
    use super::ComputedCssDimension::LengthPx;
    let (view, id) = nested();
    for (extra, expected) in [
        ("box-sizing:content-box", 196.),
        ("box-sizing:border-box", 196.),
        ("box-sizing:content-box;max-width:180px", 180.),
        ("box-sizing:border-box;max-width:180px", 160.),
        ("margin:auto", 220.),
    ] {
        let css = format!(
            "{NESTED} #inner {{width:auto;margin:0 5%;padding:8px;border:2px solid red;{extra}}} #target{{width:100cqw}}"
        );
        let actual = layout(&view, id, &css).unwrap();
        assert_eq!(actual.width, LengthPx(expected), "{extra}");
    }
    for extra in [
        "#outer{container-type:normal;width:auto} #inner{width:50%}",
        "#outer{container-type:inline-size;height:auto} #inner{container-type:size;height:50%}",
        "#inner{position:absolute;width:auto}",
        "#inner{position:absolute;width:50%}",
        "#inner{position:fixed;max-width:50%}",
        "#inner{position:absolute;box-sizing:border-box;padding:5%}",
        "#inner{aspect-ratio:2;width:auto}",
    ] {
        assert!(
            layout(&view, id, &format!("{NESTED} {extra}")).is_err(),
            "{extra}"
        );
    }
}

#[test]
fn ordinary_blocks_provide_percentage_bases_without_becoming_query_containers() {
    use super::ComputedCssDimension::LengthPx;
    let (view, id) = nested();
    for (gap, height, w, h) in [
        (8, 160, 152., 80.),
        (28, 128, 124., 60.),
        (8, 160, 152., 80.),
    ] {
        let css = format!(
            "div{{display:block;box-sizing:content-box}} #root{{width:272px}}
            #outer{{width:auto; margin:0 {gap}px; padding:8px; height:{height}px}}
            #inner{{container:tile / size; box-sizing:border-box; width:80%; height:75%; padding:5%; border:8px solid red}}
            @container (width > 1px) {{#inner{{padding:0}}}}
            #target{{width:100cqw;height:100cqh}}"
        );
        let d = layout(&view, id, &css).unwrap();
        assert_eq!((d.width, d.height), (LengthPx(w), LengthPx(h)));
    }
    for (kind, expected) in [("normal", 640.), ("inline-size", 640.), ("size", 160.)] {
        let css = format!(
            "{NESTED} #outer{{container-type:{kind}}} #inner{{width:50%;height:50%}}
             #target{{width:100cqw;height:100cqh}}"
        );
        let d = layout(&view, id, &css).unwrap();
        assert_eq!((d.width, d.height), (LengthPx(120.), LengthPx(expected)));
        let d = layout(&view, id, &format!("{css} #inner{{container-type:size}}")).unwrap();
        assert_eq!(d.height, LengthPx(80.));
    }
}

#[test]
fn only_the_full_document_starts_with_the_viewport_as_its_containing_block() {
    use super::ComputedCssDimension::LengthPx;
    let (snapshot, root) = view(None);
    let tree = StyloDocumentView::new_root_html_shared(snapshot.clone(), root).unwrap();
    let fragment = StyloDocumentView::new_html_fragment_child_shared(snapshot, root).unwrap();
    for width in ["auto", "50%"] {
        let css = format!("div{{display:block;container-type:size;width:{width};height:25%}}");
        layout(&tree, root.id(), &css).unwrap();
        assert!(layout(&fragment, root.id(), &css).is_err());
    }
    let (view, id) = nested();
    let css = format!(
        "{NESTED} #root{{width:360px}} #outer{{container-type:normal}} #inner{{width:50%}} #target{{width:100cqw}}"
    );
    assert_eq!(layout(&view, id, &css).unwrap().width, LengthPx(120.));
    for extra in [
        "#outer{height:auto} #inner{container-type:size;height:50%}",
        "#outer{display:flex}",
        "#outer{display:grid}",
        "#outer{position:absolute;width:50%}",
    ] {
        assert!(
            layout(&view, id, &format!("{css} {extra}")).is_err(),
            "{extra}"
        );
    }
}

#[test]
fn size_contained_auto_height_has_a_zero_query_and_no_percentage_basis() {
    use super::ComputedCssDimension::LengthPx;
    let (view, id) = nested();
    for (height, width, expected) in [
        ("auto", 24., 0.),
        ("50%", 40., 24.),
        ("0px", 40., 24.),
        ("auto", 24., 0.),
    ] {
        let css = format!(
            "{NESTED}
            #inner{{container:tile / size;box-sizing:border-box;padding:8px;border:8px solid;
                height:{height};min-height:80px}}
            #target{{height:50cqb;width:40px}}
            @container tile (height:0px){{#target{{width:24px}}}}"
        );
        let d = layout(&view, id, &css).unwrap();
        assert_eq!(d.width, LengthPx(width), "{height}");
        assert_eq!(d.height, LengthPx(expected), "{height}");
    }
    let css = format!("{NESTED} #outer{{height:auto;min-height:60px}} #target{{height:100cqh}}");
    assert_eq!(layout(&view, id, &css).unwrap().height, LengthPx(0.));
    let child = format!("{css} #inner{{container-type:size;height:50%}}");
    assert!(layout(&view, id, &child).is_err());
}
