use super::*;

fn replace_once(source: &str, from: &str, to: &str) -> String {
    assert!(
        source.contains(from),
        "fixture fragment not found: {from:?}"
    );
    source.replacen(from, to, 1)
}

fn first_scene_source() -> String {
    let scene = serde_json::from_str::<Value>(
        MATRIX
            .lines()
            .nth(1)
            .expect("matrix should contain a first scene"),
    )
    .expect("first matrix scene should be valid JSON");
    source_for(&scene)
}

fn assert_cascade_failed_atomically(name: &str, source: &str) {
    let (_, layout) = run(source);
    assert_eq!(
        layout.state,
        crate::session::RuntimeLayoutState::Failed,
        "{name} must fail before layout publication: {:?}",
        layout.error
    );
    assert_eq!(
        layout.error.as_ref().map(|failure| failure.code),
        Some("cascade_failed"),
        "{name} should be rejected by the cascade boundary"
    );
    assert!(
        layout.completed.is_none(),
        "{name} must not publish frames or paint"
    );
}

#[test]
fn parsed_root_html_repeated_text_vertical_writing_mode_fails_before_layout_publication() {
    let source = replace_once(
        &first_scene_source(),
        "font-family: monospace;",
        "font-family: monospace; writing-mode: vertical-rl;",
    );
    assert_cascade_failed_atomically("vertical writing mode", &source);
}
