import { execFileSync, spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdtemp, rename, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import assert from 'node:assert/strict';
import { buildCases } from './module-fixtures.mjs';

const [bin, devices, simulator, emulator] = process.argv.slice(2);
assert.ok(bin && devices && simulator && /^emulator-[0-9]+$/.test(emulator));
const local = await mkdtemp(join(tmpdir(), 'spinon-modules-'));
const remote = '/data/local/tmp/spinon-modules-' + randomUUID();
const adb = (...args) => execFileSync('adb', ['-s', emulator, ...args], { timeout: 30000, stdio: 'pipe' });

async function verify(platform, command, args, move) {
  console.log('platform=' + platform);
  const child = spawn(command, args, { stdio: ['ignore', 'pipe', 'pipe'], timeout: 30000 });
  let log = '';
  let moved;
  const status = new Promise((resolve, reject) => {
    child.on('close', resolve);
    child.on('error', reject);
  });
  for (const stream of [child.stdout, child.stderr]) {
    stream.setEncoding('utf8');
    stream.on('data', data => {
      log += data;
      if (!moved && log.includes('ready=remove-source')) {
        moved = Promise.resolve().then(move);
        moved.catch(() => child.kill());
      }
    });
  }
  const code = await status;
  process.stdout.write(log);
  assert.ok(moved, '입력 이동 단계에 도달하지 못했습니다');
  await moved;
  assert.equal(code, 0);
  for (const tool of ['vite','rspack']) {
    assert.ok(log.includes('bundle=' + tool + ' lazy=once namespace=same document=대기,열기1,열기2'));
  }
  assert.match(log, /cycle=ok meta=ok cache=ok errors=ok origin=ok immutable=ok/);
}

let created = false;
try {
  await buildCases(local);
  const ios = join(local, 'ios');
  await verify('ios', 'xcrun', ['simctl','--set',devices,'spawn',simulator,
    join(bin,'ios-session'),'--modules',ios], () => rename(join(ios,'raw'),join(ios,'removed')));
  adb('shell','mkdir',remote);
  created = true;
  adb('push',join(bin,'android-session'),remote + '/runner');
  adb('shell','chmod','700',remote + '/runner');
  adb('push',join(local,'android'),remote + '/input');
  await verify('android', 'adb', ['-s',emulator,'shell',remote + '/runner','--modules',remote + '/input'],
    () => adb('shell','mv',remote + '/input/raw',remote + '/input/removed'));
} finally {
  if (created) adb('shell','rm','-r',remote);
  await rm(local, { recursive: true, force: true });
}
