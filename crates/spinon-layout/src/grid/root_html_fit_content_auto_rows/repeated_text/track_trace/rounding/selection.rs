pub(super) fn one_fit_fallback_if_needed<T>(
    replay_matches_trace: bool,
    capture_fallback: bool,
    compute_fallback: impl FnOnce() -> Option<T>,
) -> Option<T> {
    (!replay_matches_trace || capture_fallback)
        .then(compute_fallback)
        .flatten()
}
