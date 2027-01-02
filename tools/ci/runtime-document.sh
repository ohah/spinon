#!/bin/sh
# 일치하는 테스트가 없어도 Cargo는 성공하므로 핵심 조회의 실행 결과를 확인한다.
set -eu

focus=session::ua_cascade::partial_layout_tests::editor_focus::focus_updates_ancestor_and_sibling_without_reusing_the_previous_style_or_layout
position=session::ua_cascade::partial_layout_tests::filtered_position::filtered_child_positions_follow_sibling_changes_in_queries_and_layout
required=session::ua_cascade::partial_layout_tests::required::required_updates_queries_and_sibling_width_after_attribute_changes
validity=session::ua_cascade::partial_layout_tests::validity::validity_updates_sibling_after_value_and_eligibility_changes
url=session::ua_cascade::partial_layout_tests::validity::leaving_url_and_rewriting_the_same_default_refreshes_placeholder_and_validity
email_state=host::document::query::validity_tests::email_type_mismatch_matches_chrome_for_single_and_multiple_values
email_layout=session::ua_cascade::partial_layout_tests::validity::email_format_repaints_the_sibling_on_multiple_and_value_changes
input_mode=host::document::input_kind_tests::switching_to_an_attribute_mode_keeps_the_value_in_the_same_budget
input_cost=host::document::input_kind_tests::switching_input_mode_reserves_the_missing_attribute_name_atomically
email_units=host::document::input_kind_tests::email_list_releases_only_actual_padding_and_rejects_invalid_writes
email_multiple=host::document::input_kind_tests::email_multiple_preserves_clean_default_until_the_attribute_is_written
url_state=host::document::query::validity_tests::url_type_mismatch_matches_chrome_for_current_utf16_values
url_layout=session::ua_cascade::partial_layout_tests::validity::url_format_updates_the_sibling_after_edit_and_custom_error
kind=host::document::input_kind_tests::selection_kind_is_distinct_from_the_native_editor
edited=session::ua_cascade::partial_layout_tests::validity::edited_input_repaints_the_sibling_without_overwriting_default_value
custom=session::ua_cascade::partial_layout_tests::validity::custom_validity_repaints_the_sibling_without_an_attribute_change
tap=session::ua_cascade::partial_layout_tests::tap::tap_replaces_layout_and_restores_it_without_a_document_edit
expiry=session::scheduler::select::tests::tap_expiry_does_not_consume_a_timer_or_an_input_turn
exception=session::tests::button::touch_exception_releases_without_a_js_timer_or_another_command
frame_order=session::frames::tests::continuous_replacement_keeps_frame_turns
frame_timer=session::frames::tests::coalescing_orders_timers_by_first_readiness_and_uses_latest_age
frame_epoch=session::frames::tests::epoch_changes_discard_both_position_and_sample
frame_full=session::frames::tests::full_queue_preserves_priority_and_frame_position
frame_signals=session::frames::tests::frame_signal_counts_survive_epoch_changes_and_stop
frame_worker=session::tests::frames::replacing_frame_before_worker_resumes_keeps_its_position
transition=session::ua_cascade::partial_layout_tests::transitions::transitions_match_chrome_at_the_same_time
transition_scene=session::ua_cascade::partial_layout_tests::transitions::scenes_of_one_transition_keep_their_document_and_layout
transition_event=session::ua_cascade::partial_layout_tests::transitions::events::events_match_chrome
transition_frame=session::tests::frames::a_transition_recomputes_styles_once_per_submitted_scene
if output=$(cargo test --locked -p spinon-runtime --lib -- --format pretty host::document:: "$focus" "$position" "$required" "$validity" "$custom" "$edited" "$url" "$url_layout" "$email_layout" "$tap" "$expiry" "$exception" session::frames::tests:: "$frame_worker" "$transition" "$transition_scene" "$transition_event" "$transition_frame"); then
    printf '%s\n' "$output"
else
    status=$?
    printf '%s\n' "$output" >&2
    exit "$status"
fi

probe=host::document::selection_tests::active_input_query_follows_validated_focus_even_without_selection_motion
if ! printf '%s\n' "$output" | grep -Fx "test $probe ... ok" >/dev/null; then
    printf '%s\n' '활성 입력 조회 테스트의 성공 기록이 없습니다.' >&2
    exit 1
fi
if ! printf '%s\n' "$output" | grep -Fx "test $focus ... ok" >/dev/null; then
    printf '%s\n' '포커스에 따른 스타일과 배치 테스트의 성공 기록이 없습니다.' >&2
    exit 1
fi
if ! printf '%s\n' "$output" | grep -Fx "test $position ... ok" >/dev/null; then
    printf '%s\n' '조건에 맞는 형제 순번 검사 기록이 없습니다.' >&2
    exit 1
fi
if ! printf '%s\n' "$output" | grep -Fx "test $required ... ok" >/dev/null; then
    printf '%s\n' '필수 입력에 따른 형제 배치 검사 기록이 없습니다.' >&2
    exit 1
fi
if ! printf '%s\n' "$output" | grep -Fx "test $validity ... ok" >/dev/null; then
    printf '%s\n' '입력 유효성에 따른 형제 배치 검사 기록이 없습니다.' >&2
    exit 1
fi
if ! printf '%s\n' "$output" | grep -Fx "test $custom ... ok" >/dev/null; then
    printf '%s\n' '앱 오류에 따른 형제 배치 검사 기록이 없습니다.' >&2
    exit 1
fi
if ! printf '%s\n' "$output" | grep -Fx "test $edited ... ok" >/dev/null; then
    printf '%s\n' '현재 값에 따른 형제 배치 검사 기록이 없습니다.' >&2
    exit 1
fi
for test_name in "$kind" "$url" "$url_state" "$url_layout" "$email_state" "$email_layout" "$email_units" "$email_multiple" "$input_mode" "$input_cost"; do
    if ! printf '%s\n' "$output" | grep -Fx "test $test_name ... ok" >/dev/null; then
        printf '입력 종류 검사 기록이 없습니다. %s\n' "$test_name" >&2
        exit 1
    fi
done
for test_name in "$tap" "$expiry" "$exception"; do
    if ! printf '%s\n' "$output" | grep -Fx "test $test_name ... ok" >/dev/null; then
        printf '탭 검사 기록이 없습니다. %s\n' "$test_name" >&2
        exit 1
    fi
done
for test_name in "$frame_order" "$frame_timer" "$frame_epoch" "$frame_full" "$frame_signals" "$frame_worker"; do
    if ! printf '%s\n' "$output" | grep -Fx "test $test_name ... ok" >/dev/null; then
        printf '프레임 대기 순서 검사 기록이 없습니다. %s\n' "$test_name" >&2
        exit 1
    fi
done
for test_name in "$transition" "$transition_scene" "$transition_event" "$transition_frame"; do
    if ! printf '%s\n' "$output" | grep -Fx "test $test_name ... ok" >/dev/null; then
        printf '전환 검사 기록이 없습니다. %s\n' "$test_name" >&2
        exit 1
    fi
done
