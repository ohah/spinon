import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {runInNewContext} from 'node:vm';

// 독립 HTML로도 배포하는 로드맵의 실제 파싱 함수를 DOM과 네트워크 없이 실행한다.
const html = readFileSync(new URL('../../spec/public/roadmap.html', import.meta.url), 'utf8');
const code = html.slice(html.indexOf('    function markdownText('), html.indexOf('    function renderAdditionalTasks('));
const parse = runInNewContext(code + '\nparseOfficialTasks');
const status = readFileSync(new URL('../../spec/STATUS.md', import.meta.url), 'utf8');

test('현재 상태 대장의 모든 체크 행을 순서와 값까지 대조한다', () => {
  const {officialTasks, statuses} = parse(status);
  const lines = status.split(/\r?\n/).map(line => line.trimStart()).filter(line => /^- \[[ xX]\] /.test(line));
  assert.equal(officialTasks.length, lines.length);
  assert.equal(statuses.size, lines.length);
  lines.forEach((line, i) => {
    const task = officialTasks[i];
    assert.equal(statuses.get(task.key), line[3].toLowerCase() === 'x' ? 'done' : 'open', line);
    if (task.stableId) assert.ok(line.includes('**' + task.code + ' ' + task.title + '**'));
  });
  assert.ok(officialTasks.some(t => t.code === 'C11' && t.title === 'CSS Grid'));
  for (const [id, min] of [['S03.3', 8], ['C02.2', 3], ['C04', 2]]) {
    assert.ok(officialTasks.filter(t => t.code.startsWith(id + ' 하위 ')).length >= min, id);
  }
});

test('들여쓰기와 제목으로 상위를 구분하고 코드 블록은 건너뛴다', () => {
  const input = [
    '- [ ] <span id="grid"></span>**C11 CSS Grid**',
    '  - [X] **C11.1 첫째** — [예시](file.md)',
    '    - [x] **구현** — 하나', '  - [ ] **미구현 하위 항목 · 둘** — 설명',
    '~~~md', '- [ ] **C11 생략**', '~~~',
    '- [ ] **C11 다른 제목**', '\t- [x] 일반 항목',
  ].join('\r\n');
  const {officialTasks: rows, statuses} = parse(input);
  assert.equal(rows.length, 6);
  assert.equal(statuses.size, 6);
  assert.equal(rows[1].description, '예시');
  assert.equal(rows[2].code, 'C11.1 하위 1');
  assert.equal(rows[3].title, '둘');
  assert.equal(rows[3].code, 'C11 하위 1');
  assert.equal(rows[5].title, '일반 항목');
  assert.notEqual(rows[3].key, rows[5].key);
  assert.equal(statuses.get(rows[1].key), 'done');
});

test('중복, 잘못된 상위나 끊긴 제목과 닫히지 않은 예시를 거절한다', () => {
  const parent = '- [ ] **C11 CSS Grid**\n';
  for (const text of ['', '  - [ ] 단독', parent.repeat(2), parent + '## 다음\n  - [ ] 상위 없음',
    parent + '  - [x] **C11.1 미완성', parent + '- [ ]', parent + '~~~md']) {
    assert.throws(() => parse(text));
  }
});
