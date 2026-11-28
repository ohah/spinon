#[test]
fn temporary_two_fit_zero_fractional_cap_runtime_probe() {
    let mut record = candidate_record();
    record["scene"]["trackList"] = Value::String(
        "fit-content(10.01px) fit-content(10.01px) min-content min-content max-content auto"
            .to_owned(),
    );
    record["scene"]["minimum"] = Value::String("0".to_owned());
    let source = source_for(&record);
    std::fs::write("/private/tmp/spinon-c11-4-two-fit-zero-cap-probe-pass01.html", &source).unwrap();
    let (session, layout) = super::super::run(&source);
    eprintln!(
        "two-fit zero-cap probe: state={:?}, layout_error={:?}, cascade_error={:?}",
        layout.state,
        layout.error,
        session.ua_cascade_snapshot().error
    );
    if let Some(completed) = &layout.completed {
        let trace = &completed.grid_track_sizing_diagnostics.as_ref().unwrap().traces[0];
        let normalization = trace.row_normalization_trace.as_ref().unwrap();
        eprintln!(
            "two-fit zero-cap probe rows={} mode={} target={} path={} pre_stretch={:?} final={:?}",
            trace.used_rows.used_track_list,
            normalization.residual_rounding,
            normalization.target_total_units,
            normalization.path,
            normalization.pre_stretch_units,
            normalization.final_units
        );
        eprintln!("two-fit zero-cap residual allocation={:?}", normalization.residual_allocation);
    }
    assert_eq!(layout.state, crate::session::RuntimeLayoutState::Ready);
}
