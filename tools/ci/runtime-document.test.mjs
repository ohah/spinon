import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';

const root = new URL('../../', import.meta.url);
const probe = 'test host::document::selection_tests::active_input_query_follows_validated_focus_even_without_selection_motion ... ';
const focus = 'session::ua_cascade::partial_layout_tests::editor_focus::focus_updates_ancestor_and_sibling_without_reusing_the_previous_style_or_layout';
const position = 'session::ua_cascade::partial_layout_tests::filtered_position::filtered_child_positions_follow_sibling_changes_in_queries_and_layout';
const required = 'session::ua_cascade::partial_layout_tests::required::required_updates_queries_and_sibling_width_after_attribute_changes';
const validity = 'session::ua_cascade::partial_layout_tests::validity::validity_updates_sibling_after_value_and_eligibility_changes';
const url = 'session::ua_cascade::partial_layout_tests::validity::leaving_url_and_rewriting_the_same_default_refreshes_placeholder_and_validity';
const emailState = 'host::document::query::validity_tests::email_type_mismatch_matches_chrome_for_single_and_multiple_values';
const emailLayout = 'session::ua_cascade::partial_layout_tests::validity::email_format_repaints_the_sibling_on_multiple_and_value_changes';
const inputMode = 'host::document::input_kind_tests::switching_to_an_attribute_mode_keeps_the_value_in_the_same_budget';
const inputCost = 'host::document::input_kind_tests::switching_input_mode_reserves_the_missing_attribute_name_atomically';
const emailUnits = 'host::document::input_kind_tests::email_list_releases_only_actual_padding_and_rejects_invalid_writes';
const emailMultiple = 'host::document::input_kind_tests::email_multiple_preserves_clean_default_until_the_attribute_is_written';
const urlState = 'host::document::query::validity_tests::url_type_mismatch_matches_chrome_for_current_utf16_values';
const urlLayout = 'session::ua_cascade::partial_layout_tests::validity::url_format_updates_the_sibling_after_edit_and_custom_error';
const kind = 'host::document::input_kind_tests::selection_kind_is_distinct_from_the_native_editor';
const edited = 'session::ua_cascade::partial_layout_tests::validity::edited_input_repaints_the_sibling_without_overwriting_default_value';
const custom = 'session::ua_cascade::partial_layout_tests::validity::custom_validity_repaints_the_sibling_without_an_attribute_change';
const touch = [
  'session::ua_cascade::partial_layout_tests::tap::tap_replaces_layout_and_restores_it_without_a_document_edit',
  'session::scheduler::select::tests::tap_expiry_does_not_consume_a_timer_or_an_input_turn',
  'session::tests::button::touch_exception_releases_without_a_js_timer_or_another_command',
];
const frames = [
  'session::frames::tests::continuous_replacement_keeps_frame_turns',
  'session::frames::tests::coalescing_orders_timers_by_first_readiness_and_uses_latest_age',
  'session::frames::tests::epoch_changes_discard_both_position_and_sample',
  'session::frames::tests::full_queue_preserves_priority_and_frame_position',
  'session::frames::tests::frame_signal_counts_survive_epoch_changes_and_stop',
  'session::tests::frames::replacing_frame_before_worker_resumes_keeps_its_position',
];
const transitions = [
  'session::ua_cascade::partial_layout_tests::transitions::transitions_match_chrome_at_the_same_time',
  'session::ua_cascade::partial_layout_tests::transitions::scenes_of_one_transition_keep_their_document_and_layout',
  'session::ua_cascade::partial_layout_tests::transitions::events::events_match_chrome',
  'session::tests::frames::a_transition_recomputes_styles_once_per_submitted_scene',
];
const passed = [focus, position, required, validity, ...touch, ...frames, custom, edited, kind, url, urlState, urlLayout, emailState, emailLayout, emailUnits, emailMultiple, inputMode, inputCost, ...transitions].map(name => '\ntest ' + name + ' ... ok');
const bun = readFileSync(new URL('mise.toml', root), 'utf8').match(/^bun = "([^"]+)"/m)[1];

// 13522eb9b에서 문서 검사 성공 뒤 세 번째 호출을 모형이 거부했다.
// 문서까지 두 번, 지연 스타일과 내장 그래프까지 네 번 호출하고 첫 실패에서 멈춘다.
const stages = ['core', 'document', 'styles', 'embedded'];
function run(t, output, status = 0, incremental, through = 'document', fail = false) {
  const dir = mkdtempSync(join(tmpdir(), 'spinon-document-ci-'));
  t.after(() => rmSync(dir, {recursive: true, force: true}));
  const mock = (name, body) => writeFileSync(join(dir, name), '#!/bin/sh\nset -eu\n' + body, {mode: 0o700});
  mock('bun', `if [ "$1" = --version ]; then echo "${bun}"; exit 0; fi
echo '후속 검사 진입'
exit 79`);
  mock('cargo', `observe() {
  echo "증분 $CARGO_INCREMENTAL $1" >&2
  if [ "$FAIL_AT" = "$1" ]; then exit 101; fi
}
case " $* " in
  *' -p spinon-core '*) observe core ;;
  *' -p spinon-runtime --lib -- --format pretty host::document:: ${focus} ${position} ${required} ${validity} ${custom} ${edited} ${url} ${urlLayout} ${emailLayout} ${touch.join(" ")} session::frames::tests:: ${frames.at(-1)} ${transitions.join(" ")} '*) observe document; printf '%s\\n' "$REPORT"; exit "$STATUS" ;;
  ' test --locked -p spinon-runtime --lib --features cli-document-style session::modules::styles::tests:: ') observe styles ;;
  ' test --locked -p spinon-ffi --lib --features ota-preview runtime_gpu::ffi::embedded::tests:: ') observe embedded ;;
  *) exit 78 ;;
esac`);
  const env = {...process.env, PATH: dir + ':' + process.env.PATH, REPORT: output, STATUS: String(status)};
  env.FAIL_AT = fail ? through : '';
  if (incremental === undefined) delete env.CARGO_INCREMENTAL;
  else env.CARGO_INCREMENTAL = incremental;
  const result = spawnSync('sh', ['tools/ci/regression.sh'], {cwd: root, encoding: 'utf8', env});
  assert.ifError(result.error);
  const expected = stages.slice(0, stages.indexOf(through) + 1);
  assert.deepEqual(result.stderr.match(/^증분 .*$/gm),
    expected.map(name => '증분 ' + (incremental ?? '0') + ' ' + name), result.stderr);
  return result;
}

test('활성 입력 조회가 통과해야 후속 검사에 진입하며 호출자의 증분 설정을 유지한다', t => {
  for (const value of [undefined, '1']) {
    const {status, stdout} = run(t, probe + 'ok' + passed.join(''), 0, value, 'embedded');
    assert.equal(status, 79);
    assert.match(stdout, /후속 검사 진입/);
  }
});

test('지연 스타일과 내장 그래프 검사 중 처음 실패한 단계에서 멈춘다', t => {
  for (const stage of ['styles', 'embedded']) {
    const {status, stdout} = run(t, probe + 'ok' + passed.join(''), 0, '1', stage, true);
    assert.equal(status, 101);
    assert.doesNotMatch(stdout, /후속 검사 진입/);
  }
});

test('빈 실행과 무시한 조회, 이름 일부가 같은 다른 검사를 거부한다', t => {
  for (const line of ['running 0 tests', probe + 'ignored', 'prefix ' + probe + 'ok', probe + 'ok extra']) {
    const {status, stdout, stderr} = run(t, line);
    assert.equal(status, 1);
    assert.doesNotMatch(stdout, /후속 검사 진입/);
    assert.match(stderr, /활성 입력 조회 테스트의 성공 기록이 없습니다/);
  }
});

test('문서가 통과해도 포커스 배치 검사가 제외되면 멈춘다', t => {
  const {status, stdout, stderr} = run(t, probe + 'ok\ntest ' + focus + ' ... ignored');
  assert.equal(status, 1);
  assert.match(stderr, /포커스에 따른 스타일과 배치 테스트의 성공 기록이 없습니다/);
  assert.doesNotMatch(stdout, /후속 검사 진입/);
});

test('조건에 맞는 형제 순번을 확인하지 않은 실행은 거부한다', t => {
  const {status, stderr} = run(t, probe + 'ok' + passed.filter((_, i) => i !== 1).join(''));
  assert.equal(status, 1);
  assert.match(stderr, /조건에 맞는 형제 순번 검사 기록이 없습니다/);
});

test('필수 입력에 따른 형제 배치가 누락되면 거부한다', t => {
  const {status, stderr} = run(t, probe + 'ok' + passed.filter((_, i) => i !== 2).join(''));
  assert.equal(status, 1);
  assert.match(stderr, /필수 입력에 따른 형제 배치 검사 기록이 없습니다/);
});

test('입력 유효성에 따른 형제 배치 검사가 없으면 거부한다', t => {
  const {status, stderr} = run(t, probe + 'ok' + passed.filter(line => !line.includes(validity)).join(''));
  assert.equal(status, 1);
  assert.match(stderr, /입력 유효성에 따른 형제 배치 검사 기록이 없습니다/);
});

test('현재 값에 따른 형제 배치가 누락되면 거부한다', t => {
  const {status, stderr} = run(t, probe + 'ok' + passed.filter(line => !line.includes(edited)).join(''));
  assert.equal(status, 1);
  assert.match(stderr,/현재 값에 따른 형제 배치/);
});

test('앱 오류에 따른 형제 배치가 누락되면 거부한다', t => {
  const {status, stderr} = run(t, probe + 'ok' + passed.filter(line => !line.includes(custom)).join(''));
  assert.equal(status, 1);
  assert.match(stderr, /앱 오류에 따른 형제 배치 검사 기록이 없습니다/);
});

test('일반 입력의 선택과 주소 전환 후 스타일 검사를 모두 확인한다', t => {
  for (const name of [kind, url, urlState, urlLayout, emailState, emailLayout, emailUnits, emailMultiple, inputMode, inputCost]) {
    const {status, stdout, stderr} = run(t, probe + 'ok' + passed.filter(line => !line.includes(name)).join(''));
    assert.equal(status, 1);
    assert.ok(stderr.includes('입력 종류 검사 기록이 없습니다. ' + name));
    assert.doesNotMatch(stdout, /후속 검사 진입/);
  }
});

test('탭의 배치, 기한, 예외 뒤 해제를 각각 확인한다', t => {
  for (const line of passed.slice(4, 4 + touch.length)) {
    const {status, stderr} = run(t, probe + 'ok' + passed.filter(x => x !== line).join(''));
    assert.equal(status, 1);
    assert.match(stderr, /탭 검사 기록이 없습니다/);
  }
});

test('일반 명령과 프레임의 순서 및 작업자 검사 누락을 각각 거부한다', t => {
  for (const name of frames) {
    const {status, stdout, stderr} = run(t, probe + 'ok' + passed.filter(line => !line.includes(name)).join(''));
    assert.equal(status, 1);
    assert.ok(stderr.includes('프레임 대기 순서 검사 기록이 없습니다. ' + name));
    assert.doesNotMatch(stdout, /후속 검사 진입/);
  }
});

test('전환의 비교와 장면, 프레임 검사 누락을 각각 거부한다', t => {
  for (const name of transitions) {
    const {status, stdout, stderr} = run(t, probe + 'ok' + passed.filter(line => !line.includes(name)).join(''));
    assert.equal(status, 1);
    assert.ok(stderr.includes('전환 검사 기록이 없습니다. ' + name));
    assert.doesNotMatch(stdout, /후속 검사 진입/);
  }
});

test('조회가 성공해도 다른 검사가 실패하면 원래 오류와 종료값을 전달한다', t => {
  const {status, stdout, stderr} = run(t, probe + 'ok\n다른 검사 실패', 101);
  assert.equal(status, 101);
  assert.match(stderr, /다른 검사 실패/);
  assert.doesNotMatch(stdout, /후속 검사 진입/);
});
