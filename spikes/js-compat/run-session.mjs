import { browserSession } from '../../packages/cli/scripts/browser-session.mjs';
import { execFileSync } from 'node:child_process';
import { writeFileSync, readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';
import { bundle } from './bundle.mjs';

const [target, directory, id] = process.argv.slice(2);
assert.ok(['web', 'ios', 'android'].includes(target));
const dir = target === 'web' ? null : mkdtempSync(join(tmpdir(), 'spinon-j02-'));
const call = (cmd, ...args) => execFileSync(cmd, args, { timeout: 20000, encoding: 'utf8' }).trim();
const input = readFileSync(new URL('timers.js', import.meta.url), 'utf8');
const diagnostics = readFileSync(new URL('diagnostics.js', import.meta.url), 'utf8');
const adb = (...args) => call('adb', '-s', id, ...args);
function referenceCase(name, path) {
  const source = readFileSync(new URL(name + '.js', import.meta.url), 'utf8');
  const expected = JSON.parse(readFileSync(new URL(
    '../../spec/internal/evidence/' + path + '/chrome.json', import.meta.url), 'utf8'));
  assert.ok(Array.isArray(expected) && expected.length);
  if (name === 'url') {
    // 공백 호스트와 빈 쿼리 구분자는 표준 규칙을 따르는 Node의 독립 관측을 쓴다.
    const node = JSON.parse(readFileSync(new URL(
      '../../spec/internal/evidence/' + path + '/node.json', import.meta.url), 'utf8'));
    assert.equal(expected.length, 58);
    assert.equal(node.length, expected.length);
    assert.deepEqual(node.flatMap((row, i) =>
      JSON.stringify(row) === JSON.stringify(expected[i]) ? [] : [i]), [9,16,36,37,39,40]);
    for (const index of [16,36,37,39,40]) expected[index] = node[index];
  }
  const deferred = ['abort','fetch','binary','streams'].includes(name) ? 'globalThis.compareResult = () => ' : '';
  return [name + '.js', source + '\n;' + deferred + '(' + function compare(key, expected) {
    const actual = JSON.parse(globalThis[key]);
    if (actual.length !== expected.length) throw Error(key + ' length ' + actual.length);
    expected.forEach((row, i) => {
      if (JSON.stringify(actual[i]) !== JSON.stringify(row))
        throw Error(key + '[' + i + '] ' + JSON.stringify(actual[i]) + ' != ' + JSON.stringify(row));
    });
  }.toString() + ')(' + JSON.stringify(name + 'Check') + ',' + JSON.stringify(expected) + ');'];
}
let remote, names;
try {
  const scheduler = await bundle('scheduler-live.js');
  assert.ok(scheduler.report.modules.includes('node_modules/scheduler/cjs/scheduler.production.js'));
  console.log('scheduler.sha256=' + scheduler.report.sha256);
  if (target === 'web') {
    await browserSession('spinon-j02', () => ['open','about:blank'], async browser => {
      await browser('eval', scheduler.code);
      await browser('eval', 'liveScheduler.start()');
      await browser('wait', '--fn', 'liveScheduler.trace.includes("delayed")');
      const live = JSON.parse(await browser('eval', '({trace:liveScheduler.trace,movedBack:liveScheduler.movedBack})'));
      console.log(JSON.stringify(live));
      assert.deepEqual(live, { movedBack: false,
        trace: ['input', 'normal', 'yield', 'micro', 'continued', 'delayed'] });
      await browser('eval', diagnostics);
      await browser('wait', '--fn', 'diagnostics.rejections.length >= 2');
      const observed = JSON.parse(await browser('eval', 'globalThis.diagnostics'));
      console.log(JSON.stringify(observed));
      assert.deepEqual(observed, {
        calls: ['debug', 'log', 'info', 'warn', 'error'],
        converted: 0,
        rejections: ['unhandled-a', 'unhandled-b'],
      });
      await browser('eval', input);
      await browser('wait', '--fn', 'events.includes("end")');
      const result = JSON.parse(await browser('eval', '({ua: navigator.userAgent, events})'));
      console.log(JSON.stringify(result, null, 2));
      assert.deepEqual(result.events, ['sync', 'after', 'promise', 'microtask', 'chained',
        [true, 'arg', 7], 'nested', 'next', 1, 2, 'end']);
    });
  } else {
    const { code, report } = await bundle('mobile.jsx');
    console.log('mobile.sha256=' + report.sha256);
    const renderer = await bundle('renderer.jsx');
    console.log('renderer.sha256=' + renderer.report.sha256);
    const binary = resolve(directory, target + '-session');
    const entries = [
      ['timers.js', input], ['mobile.js', code], ['renderer.js', renderer.code],
      ['diagnostics.js', diagnostics], ['scheduler.js', scheduler.code],
      ['frames.js', readFileSync(new URL('frames.js', import.meta.url), 'utf8')],
      referenceCase('url', 'j05-url-2026-12-27'),
      referenceCase('encoding', 'j05-encoding-2026-12-27'),
      referenceCase('abort', 'j05-abort-2026-12-27'),
      referenceCase('fetch', 'j06-fetch-2026-12-27'),
      referenceCase('crypto', 'j08-random-2026-12-27'),
      referenceCase('binary', 'j07-binary-2026-12-27'),
      referenceCase('streams', 'j07-streams-2026-12-27'),
    ];
    names = entries.map(([name]) => name);
    const files = entries.map(([name, text]) => {
      const file = join(dir, name);
      writeFileSync(file, text);
      return file;
    });
    if (target === 'ios') {
      const set = process.env.SPINON_SIM_DEVICE_SET;
      console.log(call('xcrun', 'simctl', ...(set ? ['--set', set] : []), 'spawn', id, binary, ...files));
    } else {
      assert.match(id, /^emulator-\d+$/);
      const path = adb('shell', 'mktemp -d /data/local/tmp/spinon-j02.XXXXXXXX');
      assert.match(path, /^\/data\/local\/tmp\/spinon-j02\.[a-zA-Z0-9]{8}$/);
      remote = path;
      adb('push', binary, ...files, remote + '/');
      adb('shell', 'chmod 700 ' + remote + '/android-session');
      console.log(adb('shell', 'cd ' + remote + ' && ./android-session ' + names.join(' ')));
    }
  }
} finally {
  if (dir) rmSync(dir, { recursive: true });
  if (remote) {
    adb('shell', 'rm -f', ...['android-session', ...names].map(name => remote + '/' + name));
    adb('shell', 'rmdir', remote);
  }
}
