use super::*;

#[test]
fn c19_runtime_profile_rejects_inline_visibility_variables_at_calculation_route() {
    for function_name in ["var", "vaR", "vAr", "vAR", "Var", "VaR", "VAr", "VAR"] {
        let child_style = format!(
            "display:block;width:40px;height:30px;--leaf-visibility:hidden;visibility:{function_name}(--leaf-visibility)"
        );
        let (snapshot, _, children) = make_layout_snapshot(
            "display:block;width:240px;height:120px",
            &[&child_style],
            false,
            None,
        );
        let request = WorkRequest {
            key: key_for(&snapshot, EnvironmentRevision::INITIAL),
            snapshot,
            viewport: CssViewport::C04_FIXTURE,
            previous_snapshot: None,
            force_full: true,
            invalidation: None,
            previous_styles: None,
        };

        let calculation = compute_request_for_c19_box_paint_opacity(&request)
            .expect("unsupported inline CSS is reported as a layout result");
        assert_eq!(calculation.roots.len(), 1);
        assert_eq!(
            calculation.layout.unwrap_err(),
            layout_failure(
                "unsupported_inline_property",
                Some(children[0].id().get()),
                Some("visibility".to_owned()),
            ),
        );
    }
}
