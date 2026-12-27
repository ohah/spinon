import { execFileSync } from 'node:child_process';
import { writeFileSync, readFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';
import { bundle } from './bundle.mjs';

const [target, directory, id] = process.argv.slice(2);
assert.ok(['web', 'ios', 'android'].includes(target));
const dir = mkdtempSync(join(tmpdir(), 'spinon-j02-'));
const call = (cmd, ...args) => execFileSync(cmd, args, { timeout: 20000, encoding: 'utf8' }).trim();
const input = readFileSync(new URL('timers.js', import.meta.url), 'utf8');
const diagnostics = readFileSync(new URL('diagnostics.js', import.meta.url), 'utf8');
const browser = (...args) => call(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  '--session', 'spinon-j02-' + process.pid, ...args);
const adb = (...args) => call('adb', '-s', id, ...args);
let remote;
try {
  const scheduler = await bundle('scheduler-live.js');
  assert.ok(scheduler.report.modules.includes('node_modules/scheduler/cjs/scheduler.production.js'));
  console.log('scheduler.sha256=' + scheduler.report.sha256);
  if (target === 'web') {
    browser('open', 'about:blank');
    browser('eval', scheduler.code);
    browser('eval', 'liveScheduler.start()');
    browser('wait', '--fn', 'liveScheduler.trace.includes("delayed")');
    const live = JSON.parse(browser('eval', '({trace:liveScheduler.trace,movedBack:liveScheduler.movedBack})'));
    console.log(JSON.stringify(live));
    assert.deepEqual(live, { movedBack: false,
      trace: ['input', 'normal', 'yield', 'micro', 'continued', 'delayed'] });
    browser('eval', diagnostics);
    browser('wait', '--fn', 'diagnostics.rejections.length >= 2');
    const observed = JSON.parse(browser('eval', 'globalThis.diagnostics'));
    console.log(JSON.stringify(observed));
    assert.deepEqual(observed, {
      calls: ['debug', 'log', 'info', 'warn', 'error'],
      converted: 0,
      rejections: ['unhandled-a', 'unhandled-b'],
    });
    browser('eval', input);
    browser('wait', '--fn', 'events.includes("end")');
    const result = JSON.parse(browser('eval', '({ua: navigator.userAgent, events})'));
    console.log(JSON.stringify(result, null, 2));
    assert.deepEqual(result.events, ['sync', 'after', 'promise', 'microtask', 'chained',
      [true, 'arg', 7], 'nested', 'next', 1, 2, 'end']);
  } else {
    const { code, report } = await bundle('mobile.jsx');
    console.log('mobile.sha256=' + report.sha256);
    const renderer = await bundle('renderer.jsx');
    console.log('renderer.sha256=' + renderer.report.sha256);
    const binary = resolve(directory, target + '-session');
    const files = [join(dir, 'timers.js'), join(dir, 'mobile.js'), join(dir, 'renderer.js'), join(dir, 'diagnostics.js'), join(dir, 'scheduler.js')];
    writeFileSync(files[0], input);
    writeFileSync(files[1], code);
    writeFileSync(files[2], renderer.code);
    writeFileSync(files[3], diagnostics);
    writeFileSync(files[4], scheduler.code);
    if (target === 'ios') {
      console.log(call('xcrun', 'simctl', 'spawn', id, binary, ...files));
    } else {
      assert.match(id, /^emulator-\d+$/);
      const path = adb('shell', 'mktemp -d /data/local/tmp/spinon-j02.XXXXXXXX');
      assert.match(path, /^\/data\/local\/tmp\/spinon-j02\.[a-zA-Z0-9]{8}$/);
      remote = path;
      adb('push', binary, ...files, remote + '/');
      adb('shell', 'chmod 700 ' + remote + '/android-session');
      console.log(adb('shell', 'cd ' + remote + ' && ./android-session timers.js mobile.js renderer.js diagnostics.js scheduler.js'));
    }
  }
} finally {
  rmSync(dir, { recursive: true });
  if (target === 'web') browser('close');
  if (remote) {
    adb('shell', 'rm -f', ...['android-session', 'timers.js', 'mobile.js', 'renderer.js', 'diagnostics.js', 'scheduler.js'].map(name => remote + '/' + name));
    adb('shell', 'rmdir', remote);
  }
}
