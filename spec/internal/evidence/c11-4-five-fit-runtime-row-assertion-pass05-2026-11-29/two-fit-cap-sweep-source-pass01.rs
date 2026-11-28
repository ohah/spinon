#[test]
fn temporary_two_fit_fractional_cap_sweep() {
    for cap in ["10.0001", "10.001", "10.005", "10.007", "10.008", "10.009", "10.01", "10.015"] {
        let mut record = candidate_record();
        record["scene"]["trackList"] = Value::String(format!(
            "fit-content({cap}px) fit-content({cap}px) min-content min-content max-content auto"
        ));
        record["scene"]["minimum"] = Value::String("0".to_owned());
        let source = source_for(&record);
        let (session, layout) = super::super::run(&source);
        eprintln!("two-fit cap sweep {cap}px: state={:?}, error={:?}", layout.state, layout.error);
        if let Some(completed) = &layout.completed {
            let trace = &completed.grid_track_sizing_diagnostics.as_ref().unwrap().traces[0];
            let normalization = trace.row_normalization_trace.as_ref().unwrap();
            eprintln!("two-fit cap sweep {cap}px rows={} mode={} target={} units={:?}",
                trace.used_rows.used_track_list, normalization.residual_rounding,
                normalization.target_total_units, normalization.final_units);
        }
        assert_eq!(layout.state, crate::session::RuntimeLayoutState::Ready, "cap={cap}px");
        drop(session);
    }
}
