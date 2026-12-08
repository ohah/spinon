use std::cell::Cell;

use super::selection::one_fit_fallback_if_needed;

#[test]
fn matching_replay_skips_fallback_when_capture_is_disabled() {
    let calls = Cell::new(0);
    let result = one_fit_fallback_if_needed(true, false, || {
        calls.set(calls.get() + 1);
        Some(7)
    });

    assert_eq!(result, None);
    assert_eq!(calls.get(), 0);
}

#[test]
fn mismatching_replay_computes_fallback_once() {
    let calls = Cell::new(0);
    let result = one_fit_fallback_if_needed(false, false, || {
        calls.set(calls.get() + 1);
        Some(7)
    });

    assert_eq!(result, Some(7));
    assert_eq!(calls.get(), 1);
}

#[test]
fn capture_computes_fallback_even_when_replay_matches() {
    let calls = Cell::new(0);
    let result = one_fit_fallback_if_needed(true, true, || {
        calls.set(calls.get() + 1);
        Some(7)
    });

    assert_eq!(result, Some(7));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unavailable_fallback_stays_unavailable_after_one_attempt() {
    let calls = Cell::new(0);
    let result = one_fit_fallback_if_needed(false, false, || {
        calls.set(calls.get() + 1);
        None::<u8>
    });

    assert_eq!(result, None);
    assert_eq!(calls.get(), 1);
}
