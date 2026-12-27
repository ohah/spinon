import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const read = path => readFileSync(new URL(path, import.meta.url), 'utf8');
const host = read('host.js');
const paths = { bare: null, date: 'timer', timer: 'timer', channel: 'message', immediate: 'immediate', channelOnly: 'message', noClear: 'timer' };
function capture(fn) {
  try {
    return { result: fn() };
  } catch (error) {
    return { error: error.name, reason: error.message };
  }
}

export function samples(chunks) {
  const rows = new Map([['engine', [read('fixture.js'), '({ ...engine, order })']]]);
  for (const [mode] of Object.entries(paths)) {
    for (const name of ['mobile', 'scheduling']) {
      const group = name + '-' + mode;
      const init = host + '\nconst queue = installQueue(' + JSON.stringify(mode) + ');\n' + chunks[name].code;
      const run = name === 'mobile' ? function () {
        const values = [];
        for (const event of ['mount', 'click', 'unmount']) {
          counter[event]();
          queue.drain();
          values.push(counter.read());
        }
        return values;
      } : function () {
        scheduleWork();
        queue.drain();
        delayWork();
        earlierWork();
        queue.drain();
        yieldWork(queue.step);
        queue.drain();
        return trace;
      };
      rows.set(group, [init, '({ ...(' + capture + ')(' + run + '), calls: queue.calls })']);
    }
  }
  return rows;
}

export function verify(name, row) {
  if (name === 'engine') {
    assert.deepEqual(row.order, ['sync', 'end', 'reaction', 'chained']);
    assert.deepEqual(row.map, ['after', 'second']);
    assert.deepEqual(row.set, ['a', 'b']);
    assert.deepEqual(row.bytes, [18, 52, 171, 205]);
    assert.equal(row.utc, '2025-01-02T03:04:05.006Z');
    assert.equal(row.sameGlobal, true);
    return;
  }
  const [test, mode] = name.split('-');
  const path = paths[mode];
  assert.ok(Object.hasOwn(paths, mode));
  if (!path) {
    assert.equal(row.error, 'TypeError');
    assert.match(row.reason, /localSetTimeout/);
    assert.deepEqual(row.calls, []);
    return;
  }
  if (test === 'scheduling' && (mode === 'channelOnly' || mode === 'noClear')) {
    assert.equal(row.error, 'TypeError');
    assert.match(row.reason, mode === 'channelOnly' ? /localSetTimeout/ : /localClearTimeout/);
    const expected = [[path, 0], [path, 0]];
    if (mode === 'noClear') expected.push(['timer', 8]);
    assert.deepEqual(row.calls, expected);
    return;
  }
  assert.equal(row.error, undefined, JSON.stringify(row));
  if (test === 'mobile') {
    assert.deepEqual(row.result, [['button', 0], ['button', 1], null]);
    assert.ok(row.calls.length >= 3);
    for (const item of row.calls) assert.deepEqual(item, [path, 0]);
  } else {
    assert.deepEqual(row.result, ['input', 'normal', 'continuation', 'earlier', 'delayed', 8, false, 12, false, 13, true]);
    assert.deepEqual(row.calls, [[path, 0], [path, 0], ['timer', 8], ['clear', 3], ['timer', 3], [path, 0], ['timer', 5], [path, 0], [path, 0]]);
  }
}
