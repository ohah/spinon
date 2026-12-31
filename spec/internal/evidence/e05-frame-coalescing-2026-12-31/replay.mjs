import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const names = ['script', 'modules', 'external', 'presented', 'button', 'text', 'viewport', 'style', 'snapshot'];
const idle = {accepted: 0, removed: 0, full: 0, failed: 0};
const commands = Object.fromEntries(names.map(name => [name, idle]));
// 프레임 등록, 차단, 앞뒤 명령 둘, 결과 확인
commands.script = {...idle, accepted: 5, removed: 5};
const expected = {
  version: '0.1.0-draft', capacity: 64, peak: 2, depth: [0, 0, 0], stopped: false,
  commands, selected: {timer: 0, frame: 1, network: 0, settings: 0},
};

for (const platform of ['ios', 'android']) {
  const raw = readFileSync(new URL(platform + '.log', import.meta.url), 'utf8');
  const lines = raw.trimEnd().split(/\r?\n/);
  assert.equal(lines.length, 20);
  for (const [i, line] of lines.entries()) {
    const policy = i % 2 ? 'weighted' : 'strict';
    const start = 'policy=' + policy + ' order=before,frame,after sample=positive cancel=0 blocker=-8 ';
    assert.ok(line.startsWith(start), platform + ' ' + (i + 1));
    assert.deepEqual(JSON.parse(line.slice(start.length)), expected);
  }
  console.log(platform, 'strict=10 weighted=10');
}
