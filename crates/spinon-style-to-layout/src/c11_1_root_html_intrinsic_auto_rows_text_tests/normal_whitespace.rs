use super::*;

const INPUT_VARIANTS: [(&str, &str, &str); 6] = [
    ("single-spaces", TEXT, "A"),
    ("repeated-and-edge-spaces", "  A   A A  A A A  ", "  A  "),
    ("tabs", "A\tA\tA\tA\tA\tA", "\tA\t"),
    ("segment-breaks", "A\nA\nA\nA\nA\nA", "\nA\n"),
    (
        "character-reference-carriage-returns",
        "A\rA\rA\rA\rA\rA",
        "\rA\r",
    ),
    (
        "mixed-whitespace",
        " \tA\t A\nA \r\n A \tA\nA  ",
        " \tA\r\n ",
    ),
];

#[test]
fn intrinsic_auto_rows_preserve_normal_whitespace_sources_across_the_24_scene_matrix() {
    for columns in ["min-content", "auto"] {
        let (column_range, long_lines, long_height) = match columns {
            "min-content" => ((6.0, 7.0), 6, 60.0),
            "auto" => ((39.5, 40.5), 2, 20.0),
            _ => unreachable!("fixed column test matrix"),
        };

        for (variant, long_source, short_source) in INPUT_VARIANTS {
            for reverse in [false, true] {
                let mut fixture = Fixture::with_tracks(columns, 0.0, "0");
                fixture.set_text_source(long_source);
                let before = if reverse {
                    fixture.wrapped_text
                } else {
                    fixture.last
                };
                let (short_item, short_text_source) =
                    fixture.add_text_item_before(short_source, Some(before));
                let output = fixture.compute().unwrap_or_else(|error| {
                    panic!("variant={variant}, columns={columns}, reverse={reverse}: {error:?}")
                });

                let frame = |node: HostNodeHandle| {
                    let frame = output.layout.frames[&node.id()];
                    [frame.x, frame.y, frame.width, frame.height]
                };
                let long_frame = frame(fixture.wrapped_text);
                let short_frame = frame(short_item);
                let long_y = if reverse { 20.0 } else { 10.0 };
                let short_y = if reverse { 10.0 } else { 10.0 + long_height };
                assert_eq!(frame(fixture.grid), [0.0, 0.0, 40.0, 40.0]);
                assert_eq!(frame(fixture.first), [0.0, 0.0, 0.0, 10.0]);
                assert!((column_range.0..=column_range.1).contains(&long_frame[2]));
                assert_eq!(long_frame[0], 0.0);
                assert_eq!(long_frame[1], long_y);
                assert_eq!(long_frame[3], long_height);
                assert_eq!(short_frame[0], 0.0);
                assert_eq!(short_frame[1], short_y);
                assert_eq!(short_frame[2], long_frame[2]);
                assert_eq!(short_frame[3], 10.0);
                assert_eq!(frame(fixture.last)[1], 20.0 + long_height);
                assert!(frame(fixture.last)[1] + frame(fixture.last)[3] > frame(fixture.grid)[3]);

                let long_layout = &output.layout.text_layouts[&fixture.wrapped_text.id()];
                let short_layout = &output.layout.text_layouts[&short_item.id()];
                assert_eq!(long_layout.input.sources.len(), 1);
                assert_eq!(long_layout.input.sources[0].node, fixture.text_source.id());
                assert_eq!(long_layout.input.sources[0].text, long_source);
                assert_eq!(long_layout.layout.lines.len(), long_lines);
                assert_eq!(long_layout.layout.height, long_height);
                assert_eq!(long_layout.revision, output.layout.revision);
                assert_eq!(short_layout.input.sources.len(), 1);
                assert_eq!(short_layout.input.sources[0].node, short_text_source.id());
                assert_eq!(short_layout.input.sources[0].text, short_source);
                assert_eq!(short_layout.layout.lines.len(), 1);
                assert_eq!(short_layout.layout.height, 10.0);
                assert_eq!(short_layout.revision, output.layout.revision);
            }
        }
    }
}
