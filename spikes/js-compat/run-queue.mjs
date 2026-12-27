import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import assert from 'node:assert/strict';
import { bundle } from './bundle.mjs';

const [target, directory, id] = process.argv.slice(2);
assert.ok(target === 'android' || target === 'ios');
const { code, report } = await bundle('renderer.jsx');
const binary = resolve(directory, target + '-queue');
const run = (cmd, ...args) => execFileSync(cmd, args, { encoding: 'utf8', timeout: 30000 }).trim();
const adb = (...args) => run('adb', '-s', id, ...args);
const dir = mkdtempSync(join(tmpdir(), 'spinon-button-'));
const js = join(dir, 'renderer.js');
let remote;
try {
  writeFileSync(js, code);
  console.log('renderer.sha256=' + report.sha256);
  if (target === 'android') {
    assert.match(id, /^emulator-\d+$/);
    const path = adb('shell', 'mktemp -d /data/local/tmp/spinon-button.XXXXXXXX');
    assert.match(path, /^\/data\/local\/tmp\/spinon-button\.[a-zA-Z0-9]{8}$/);
    remote = path;
    adb('push', binary, js, remote + '/');
    adb('shell', 'chmod 700 ' + remote + '/android-queue');
  }
  for (let i = 1; i <= 3; ++i) {
    const output = remote ? adb('shell', 'cd ' + remote + ' && ./android-queue renderer.js')
      : run('xcrun', 'simctl', 'spawn', id, binary, js);
    console.log('run=' + i);
    console.log(output);
    assert.match(output, /counter=0,1/);
    assert.match(output, /handlers=latest,throw,recovered root=empty/);
    assert.deepEqual([...output.matchAll(/input=(\d+) frame=(\d+)/g)].map(m => m.slice(1)),
      [['3', '1'], ['4', '1'], ['5', '2'], ['6', '2'], ['7', '2'], ['8', '2']]);
  }
} finally {
  rmSync(dir, { recursive: true });
  if (remote) {
    adb('shell', 'rm -f', remote + '/android-queue', remote + '/renderer.js');
    adb('shell', 'rmdir', remote);
  }
}
