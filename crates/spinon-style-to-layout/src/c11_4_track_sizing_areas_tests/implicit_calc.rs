use super::*;

#[test]
fn track_sizing_uses_each_implicit_calc_axis_in_authored_order() {
    let base = "display:grid;box-sizing:border-box;width:160px;height:80px;grid-template-columns:24px;grid-template-rows:12px;align-items:start;align-content:start;justify-content:start;margin:0;padding:0;border:0";
    let item = "grid-column:3 / 4;grid-row:3 / 4;width:1px;height:1px;margin:0;padding:0;border:0";
    for (declaration, x, y) in [
        (
            "grid-auto-columns:min-content max-content 25% 1fr minmax(20px,40px) fit-content(30px) calc(10% + 5px);grid-auto-rows:max-content 10px min-content",
            24.0,
            12.0,
        ),
        (
            "grid-auto-columns:calc(10% + 5px);grid-auto-rows:calc(25% + 4px)",
            45.0,
            36.0,
        ),
        (
            "grid-auto-flow:column;grid-auto-columns:calc(10% + 5px);grid-auto-rows:calc(25% + 4px)",
            45.0,
            36.0,
        ),
        (
            "grid-auto-rows:calc(25% + 4px) 10px;grid-auto-columns:5px calc(10% + 5px)",
            29.0,
            36.0,
        ),
    ] {
        let fixture = Fixture::new(&format!("{base};{declaration}"), &[("item", item)]);
        let output = fixture
            .try_compute()
            .unwrap_or_else(|err| panic!("{declaration}: {err:?}"));
        let frame = output.layout.frames[&fixture.nodes["item"].id()];
        assert_eq!(
            [frame.x, frame.y, frame.width, frame.height],
            [x, y, 1.0, 1.0],
            "{declaration}"
        );
        assert!(
            matches!(
                fixture.compute_template(),
                Err(StyleLayoutError::UnsupportedComputedValue { node, property: "grid-auto-rows", .. })
                    if node == fixture.root.id()
            ),
            "{declaration}"
        );
    }
}

#[test]
fn implicit_column_math_stays_outside_the_fixed_template_profile() {
    let fixture = Fixture::new(
        "display:grid;box-sizing:border-box;width:160px;height:80px;grid-template-columns:24px;grid-template-rows:12px;grid-auto-columns:calc(10% + 5px);margin:0;padding:0;border:0",
        &[(
            "item",
            "grid-column:3 / 4;grid-row:1 / 2;width:1px;height:1px;margin:0;padding:0;border:0",
        )],
    );
    assert!(matches!(
        fixture.compute_template(),
        Err(StyleLayoutError::UnsupportedComputedValue { node, property: "grid-auto-columns", .. })
            if node == fixture.root.id()
    ));
}
