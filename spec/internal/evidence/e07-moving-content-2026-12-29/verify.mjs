import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

function compare(name, expected, rejected) {
  const read = file => readFileSync(new URL(name + '/' + file, import.meta.url), 'utf8');
  const run = JSON.parse(read('run.json'));
  assert.equal(run.platform, 'ios');
  assert.equal(run.kind, 'probe');
  assert.equal(run.restored, true);
  assert.equal(run.exit, 0);
  const lines = read('touch.txt').trimEnd().split('\n').map(line => {
    const [time, type, ...numbers] = line.split(' ');
    assert.match(time, /^\d+\.\d{5}$/);
    assert.equal(numbers.length, 4);
    assert(numbers.every(v => /^\d+$/.test(v)));
    return {time: Number(time), type, values: numbers.map(Number)};
  });
  const entries = type => lines.filter(row => row.type === type);
  const values = type => entries(type).map(row => row.values);
  assert.equal(values('begin').length, 4);
  assert.equal(values('end').length, 4);
  assert.equal(values('retry').length + values('cancel').length + values('reject2').length, 0);
  assert.equal(values('reject').length, Number(rejected));
  assert.deepEqual(values('dispatch'), expected.map(([from, to], i) => [3+i, from, to, 0]));
  assert.deepEqual(values('send'), expected.slice(0, 4-Number(rejected)).map(pair => [...pair, 0, 0]));
  for (const [i, [from, to]] of expected.entries()) {
    const start = entries('begin')[i], end = entries('end')[i], dispatch = entries('dispatch')[i];
    assert.equal(start.values[1], from);
    assert.equal(start.values[0], end.values[0]);
    assert(start.time < end.time && end.time <= dispatch.time);
    if (i > 0) assert(end.time - start.time >= 0.22);
    // 연산 큐가 번호를 읽은 다음 메인 스레드의 완료 기록이 쓰일 수도 있다.
    const outcome = rejected && i === 3 ? entries('reject')[0] : entries('send')[i];
    assert(dispatch.time <= outcome.time);
    const submitted = entries('finish').filter(row => row.time > start.time &&
      row.time <= outcome.time && row.values[3] === 1).map(row => row.values[2]);
    assert.deepEqual(submitted, Array.from({length: to - from}, (_, j) => from + j + 1));
  }
  const cycle = run.steps[1];
  assert.equal(cycle.stage, 'cycle');
  assert.deepEqual(cycle.screens.map(s => s.phase), ['wide','pressed','active','portrait']);
  const count = rejected ? '입력 3 3 3' : '입력 4 4 4';
  assert.deepEqual(cycle.screens.map(s => s.labels.find(v => v.startsWith('입력 '))),
    ['입력 0 0 0', count, count, count]);
  assert.equal(cycle.screens.at(-1).labels.at(-1), '45');
  if (rejected) {
    assert.deepEqual(values('reject'), [[6,34,39,0]]);
    assert.equal(run.steps.length, 2);
  } else {
    assert.deepEqual(values('push'), [[1,14,0,0]]);
    assert.deepEqual(values('drain'), [[1,0,16,0]]);
    assert.deepEqual(run.steps.map(s => s.stage), ['initial','cycle','build-error','fixed','reloaded','tap']);
    assert.deepEqual(run.steps.map(s => s.scene.generation), [1,1,1,2,4,4]);
    assert.deepEqual(run.events.map(e => e.type).filter(t => t.endsWith('-error')), ['build-error','runtime-error']);
    assert(run.steps.at(-1).screens[0].labels.includes('입력 1 1 1'));
  }
}

compare('before', [[3,3],[4,7],[9,11],[34,39]], true);
compare('after', [[3,3],[8,12],[14,15],[14,16]], false);
console.log('문단 변경 중 입력 3/4 → 4/4, 복귀와 오류 복구 확인');

// Android에서 유지한 같은 프로세스의 스레드 ID를 화면마다 대조한다.
const android = JSON.parse(readFileSync(new URL('android/run.json', import.meta.url), 'utf8'));
const rounds = android.steps.slice(1, 31);
assert.equal(rounds.length, 30);
const pid = rounds[0].scene.pid;
const additions = [];
let prev;
for (const [i, row] of rounds.entries()) {
  assert.equal(row.scene.pid, pid);
  const current = new Map(row.threadList.map(t => [t.tid, t.name]));
  assert.equal(current.size, row.memory.threads);
  if (prev && i >= 10) {
    for (const id of prev.keys()) assert(current.has(id));
    for (const [id, name] of current) {
      if (!prev.has(id)) additions.push([i+1, name]);
    }
  }
  prev = current;
}
assert.deepEqual(additions, [[13,'8'],[14,'9'],[14,'A'],[22,'B']].map(([cycle, suffix]) =>
  [cycle, '[binder:' + pid + '_' + suffix + ']']));
console.log('Android 11~30회에 추가된 Binder 스레드 4개 확인');

for (const attempt of ['tg1','tg2']) {
  const file = new URL('accessibility/'+attempt+'.json',import.meta.url);
  assert.deepEqual(JSON.parse(readFileSync(file,'utf8')), [{action:'start'}]);
}
// 알림 영역을 제외하고 제목, 횟수, 대상과 버튼이 있는 영역 전체를 대조한다.
const {decodeRgbaPng} = await import('../../../../tools/css-reference/read-png-rgba.mjs');
function content(name) {
  const png = decodeRgbaPng(readFileSync(new URL(name+'.png',import.meta.url)));
  assert.equal(png.width,1206);
  assert.equal(png.height,2622);
  const bytes = Buffer.alloc(png.width * (1500-210) * 4);
  let offset = 0;
  for (let y=210;y<1500;y++) for (let x=0;x<png.width;x++) {
    bytes.set(png.getPixel(x,y),offset);
    offset += 4;
  }
  return bytes;
}
const initial = content('gesture/rspack/ios-start');
for (const group of ['rspack','vite','reconnect','reboot','after']) {
  for (let i=0;i<3;i++) {
    const name = 'accessibility/'+group+'-'+i;
    assert(initial.equals(content(name)),name);
  }
}
console.log('진단 화면 15장의 제목과 버튼 영역 픽셀 일치');
