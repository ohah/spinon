use super::*;
use spinon_style::ComputedStyleProfile;

fn opacity_request(
    parent_opacity: &str,
    child_opacity: &str,
    background_alpha: &str,
) -> (WorkRequest, HostNodeHandle, HostNodeHandle) {
    let root_style = format!(
        "display:block;position:relative;width:120px;height:100px;opacity:{parent_opacity};background-color:#123456"
    );
    let child_style = format!(
        "position:static;width:30px;height:20px;opacity:{child_opacity};background-color:rgba(51, 102, 255, {background_alpha})"
    );
    let (snapshot, root, children) =
        make_layout_snapshot(&root_style, &[&child_style], false, None);
    let request = WorkRequest {
        key: key_for(&snapshot, EnvironmentRevision::INITIAL),
        snapshot,
        viewport: CssViewport::C04_FIXTURE,
        previous_snapshot: None,
        force_full: true,
        invalidation: None,
        previous_styles: None,
    };
    (request, root, children[0])
}

fn assert_profile(
    result: &RuntimeCalculation,
    root: HostNodeHandle,
    expected: ComputedStyleProfile,
) {
    assert_eq!(result.cascade_error, None);
    assert_eq!(result.roots.len(), 1);
    assert_eq!(result.roots[0].root_node_id, root.id().get());
    assert_eq!(result.roots[0].styles.profile, expected);
}

#[test]
fn stacking_reports_the_first_unsupported_opacity_at_its_source_node() {
    for (parent, child) in [("0.5", "0"), ("1", "0"), ("1", "0.999")] {
        let (request, root, leaf) = opacity_request(parent, child, "0");
        let result = compute_request_for_block_flex_stacking(&request).unwrap();
        assert_profile(
            &result,
            root,
            ComputedStyleProfile::RuntimeBlockFlexStackingV1,
        );
        let rejected = if parent == "1" { leaf } else { root };
        assert_eq!(
            result.layout.unwrap_err(),
            layout_failure(
                "unsupported_computed_value",
                Some(rejected.id().get()),
                Some("opacity".to_owned()),
            )
        );
    }
}

#[test]
fn transparent_background_alone_does_not_create_an_opacity_group() {
    use spinon_render::RuntimePaintCommand::DrawBox;

    let (request, root, leaf) = opacity_request("1", "1", "0");
    let result = compute_request_for_block_flex_stacking(&request).unwrap();
    assert_profile(
        &result,
        root,
        ComputedStyleProfile::RuntimeBlockFlexStackingV1,
    );
    let scene = result.layout.unwrap().render_snapshot.unwrap();
    assert_eq!(scene.boxes().len(), 2);
    assert_eq!(scene.boxes()[0].node_id(), root.id());
    assert_eq!(scene.boxes()[1].node_id(), leaf.id());
    assert_eq!(scene.boxes()[1].paint(), spinon_render::RuntimePaint::None);
    assert_eq!(
        scene.paint_commands(),
        [DrawBox { index: 0 }, DrawBox { index: 1 }]
    );
    assert_eq!(
        scene.hit_test_css_point(10., 10.).unwrap().node_id(),
        leaf.id()
    );
}

#[cfg(feature = "c19-2-box-paint-opacity-fixture-test")]
#[test]
fn opacity_groups_are_preserved_without_changing_alpha_zero_hit_testing() {
    use spinon_render::RuntimePaintCommand::{BeginGroup, DrawBox, EndGroup};

    use spinon_render::{OpaqueCssSrgb, RuntimePaint};

    // 배경색의 알파와 요소의 opacity를 독립적으로 적용합니다.
    for (alpha, paint) in [
        ("0", RuntimePaint::None),
        ("1", RuntimePaint::Opaque(OpaqueCssSrgb::new(51, 102, 255))),
    ] {
        let (request, root, leaf) = opacity_request("0.5", "0", alpha);
        let result = compute_request_for_c19_box_paint_opacity(&request).unwrap();
        assert_profile(&result, root, ComputedStyleProfile::C19BoxPaintOpacityV1);
        let scene = result.layout.unwrap().render_snapshot.unwrap();
        assert_eq!(scene.boxes().len(), 2);
        assert_eq!(scene.boxes()[0].node_id(), root.id());
        assert_eq!(scene.boxes()[1].node_id(), leaf.id());
        assert_eq!(scene.boxes()[1].paint(), paint);
        assert_eq!(
            scene.paint_commands(),
            [
                BeginGroup { opacity: 0.5 },
                DrawBox { index: 0 },
                BeginGroup { opacity: 0.0 },
                DrawBox { index: 1 },
                EndGroup,
                EndGroup,
            ]
        );
        let hit = |x, y| scene.hit_test_css_point(x, y).map(|b| b.node_id());
        assert_eq!(hit(10., 10.), Some(leaf.id()));
        assert_eq!(hit(29., 19.), Some(leaf.id()));
        assert_eq!(hit(30., 10.), Some(root.id()));
        assert_eq!(hit(10., 20.), Some(root.id()));
        assert_eq!(hit(120., 10.), None);
        assert_eq!(hit(10., 100.), None);
    }
}
