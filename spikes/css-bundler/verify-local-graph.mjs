// 명시한 테스트 전용 AVD와 시뮬레이터에서 같은 명령의 JSON을 비교한다.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { captureViteResourceGraphJoin } from './vite-resource-graph-join.mjs';
import { captureRspackResourceGraphJoin } from './rspack-resource-graph-join.mjs';
import { writeLocalGraph } from './local-graph.mjs';

const [target, deviceSet, simulator, avd] = process.argv.slice(2);
assert.ok(target && deviceSet && simulator && /^emulator-[0-9]+$/.test(avd));
const app = 'net.example.app';
const runtime = 'runtime:fixture';
const serial = ['-s', avd];
const remote = '/data/local/tmp/spinon-graph-' + randomUUID();
const run = (command, ...args) => spawnSync(command, args, { encoding: 'utf8' });
function adb(...args) {
  const result = run('adb', ...serial, ...args);
  assert.equal(result.status, 0, result.stderr);
}
const bin = triple => join(target, triple, 'release', 'spinon-graph');
const temp = await mkdtemp(join(tmpdir(), 'spinon-graph-mobile-'));
const binary = remote + '/inspect';
let created = false;
try {
  adb('shell', 'mkdir', remote);
  created = true;
  adb('push', bin('aarch64-linux-android'), binary);
  adb('shell', 'chmod', '700', binary);
  for (const [tool, capture] of [['vite', captureViteResourceGraphJoin], ['rspack', captureRspackResourceGraphJoin]]) {
    for (const [platform, architecture] of [['android', 'arm64-v8a'], ['ios', 'arm64']]) {
      const localTarget = { applicationId: app, runtimeId: runtime, platform, architecture };
      const { joinedSnapshot: original, localGraph: graph } = await capture({ localTarget });
      const dir = join(temp, tool + '-' + platform);
      await writeLocalGraph(dir, graph);
      const mobile = remote + '/' + tool;
      const android = platform === 'android';
      if (android) adb('push', dir, mobile);
      const check = host => android
        ? run('adb', ...serial, 'shell', binary, mobile, app, platform, architecture, host)
        : run('xcrun', 'simctl', '--set', deviceSet, 'spawn', simulator, bin('aarch64-apple-ios-sim'),
          dir, app, platform, architecture, host);
      const result = check(runtime);
      assert.equal(result.status, 0, result.stderr);
      const report = JSON.parse(result.stdout);
      assert.equal(report.ok, true);
      assert.equal(report.graphSchemaVersion, 1);
      assert.equal(report.snapshotId, graph.manifest.snapshotId);
      assert.deepEqual(report.features, original.features.map(f => [f.id, f.entryChunkId]));
      assert.deepEqual(report.chunks, original.chunks.map(c => c.id));
      assert.deepEqual(report.imports, original.chunks.flatMap(c =>
        c.dependencies.map(d => [c.id, d.kind, d.specifier, d.chunkId])));
      assert.equal(report.objects, graph.files.size);
      const rejected = [];
      function reject(expected, host = runtime) {
        const failure = check(host);
        assert.equal(failure.status, 1, failure.stderr);
        assert.equal(failure.stdout, '');
        assert.deepEqual(JSON.parse(failure.stderr), { ok: false, error: expected });
        rejected.push(expected);
      }
      reject('Incompatible', 'runtime:other');
      const [id, bytes] = graph.files.entries().next().value;
      const object = 'objects/' + id.slice(7);
      const replace = async (file, data) => {
        await writeFile(join(dir, file), data);
        if (android) adb('push', join(dir, file), mobile + '/' + file);
      };
      const corrupt = Buffer.from(bytes);
      corrupt[0] ^= 1;
      await replace(object, corrupt);
      reject('Integrity');
      if (android) adb('shell', 'rm', mobile + '/' + object);
      else await rm(join(dir, object));
      reject('Read(NotFound)');
      await replace('manifest.json', JSON.stringify({ ...graph.manifest, graphSchemaVersion: '1' }));
      reject('Format');
      console.log(JSON.stringify({ platform, tool, report, rejected }));
    }
  }
} finally {
  if (created) adb('shell', 'rm', '-r', remote);
  await rm(temp, { recursive: true, force: true });
}
