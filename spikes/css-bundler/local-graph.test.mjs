import assert from 'node:assert/strict';
import { mkdtemp, mkdir, readFile, rm, symlink, writeFile } from 'node:fs/promises';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import test from 'node:test';
import { captureViteResourceGraphJoin } from './vite-resource-graph-join.mjs';
import { captureRspackResourceGraphJoin } from './rspack-resource-graph-join.mjs';
import { captureLocalGraph, writeLocalGraph } from './local-graph.mjs';

const app = 'net.example.app';
const runtime = 'runtime:fixture';

function compareClosure(feature, manifest) {
  const chunks = new Set([feature.entryChunkId]);
  const resources = new Set();
  for (const id of chunks) {
    const chunk = manifest.chunks.find(c => c.id === id);
    for (const dep of chunk.dependencies) chunks.add(dep.chunkId);
    resources.add(chunk.javascriptResourceId);
    for (const id of chunk.resourceIds) resources.add(id);
  }
  for (const id of resources) {
    const resource = manifest.resources.find(r => r.id === id);
    for (const edge of resource.references ?? []) resources.add(edge.resourceId);
  }
  assert.deepEqual([...chunks].sort(), feature.chunkIds);
  assert.deepEqual([...resources].sort(), feature.resourceIds);
}

for (const [tool, capture] of [['vite', captureViteResourceGraphJoin], ['rspack', captureRspackResourceGraphJoin]]) {
  for (const [platform, architecture] of [['android', 'arm64-v8a'], ['ios', 'arm64']]) {
    test(tool + ' ' + platform + ' 빌드의 청크·속성·객체가 로컬 검증 입력까지 유지된다', async t => {
      const localTarget = { applicationId: app, runtimeId: runtime, platform, architecture };
      const { joinedSnapshot: original, localGraph: graph } = await capture({ localTarget });
      const { manifest, files } = graph;
      assert.equal(graph.continuity, 'unknown');
      assert.equal(manifest.graphSchemaVersion, 1);
      assert.equal(manifest.chunks.length, tool === 'vite' ? 4 : 5);
      assert.equal(manifest.resources.length, tool === 'vite' ? 10 : 12);
      assert.equal(manifest.objects.length, files.size);
      assert.equal(manifest.features.length, 2);
      for (const feature of original.features) {
        assert.equal(manifest.chunks.find(c => c.id === feature.entryChunkId).kind, 'entry');
        compareClosure(feature, manifest);
      }
      const lazy = original.features.find(f => f.id === 'lazy-feature');
      assert.ok(manifest.chunks.some(c => c.dependencies.some(d => d.kind === 'dynamic' && d.chunkId === lazy.entryChunkId)));
      assert.deepEqual(manifest.chunks.map(c => c.dependencies), original.chunks.map(c => c.dependencies));

      const dir = await mkdtemp(join(tmpdir(), 'spinon-graph-'));
      t.after(() => rm(dir, { recursive: true, force: true }));
      const store = join(dir, 'ok');
      await writeLocalGraph(store, graph);
      await assert.rejects(writeLocalGraph(store, graph), { code: 'EEXIST' });
      assert.deepEqual(JSON.parse(await readFile(join(store, 'manifest.json'))), manifest);
      const [id, data] = files.entries().next().value;
      const objectPath = join(store, 'objects', id.slice(7));
      assert.deepEqual(await readFile(objectPath), data);
      const corrupt = Buffer.from(data);
      corrupt[0] ^= 1;
      files.set(id, corrupt);
      await assert.rejects(writeLocalGraph(join(dir, 'bad'), graph), /손상/);
      files.delete(id);
      await assert.rejects(writeLocalGraph(join(dir, 'missing'), graph), /누락/);
      files.set(id, data);
      const first = original.resources[0];
      const fake = join(dir, 'build');
      const file = join(fake, first.outputPath);
      await mkdir(join(file, '..'), { recursive: true });
      await symlink(objectPath, file);
      await assert.rejects(captureLocalGraph(original, fake, localTarget), /실제 빌드 파일/);
      await rm(file);
      await writeFile(file, corrupt);
      await assert.rejects(captureLocalGraph(original, fake, localTarget), /해시 불일치/);

      if (process.env.SPINON_GRAPH_BIN) {
        const check = (host = runtime) => spawnSync(process.env.SPINON_GRAPH_BIN,
          [store, app, platform, architecture, host], { encoding: 'utf8' });
        const success = check();
        assert.equal(success.status, 0, success.stderr);
        const report = JSON.parse(success.stdout);
        assert.deepEqual(report.features, original.features.map(f => [f.id, f.entryChunkId]));
        assert.deepEqual(report.chunks, original.chunks.map(c => c.id));
        assert.deepEqual(report.imports, original.chunks.flatMap(c =>
          c.dependencies.map(d => [c.id, d.kind, d.specifier, d.chunkId])));
        assert.equal(report.objects, files.size);
        assert.equal(report.snapshotId, manifest.snapshotId);
        assert.equal(report.graphSchemaVersion, 1);
        function rejected(result, expected) {
          assert.equal(result.status, 1);
          assert.equal(result.stdout, '');
          assert.deepEqual(JSON.parse(result.stderr), { ok: false, error: expected });
        }
        rejected(check('wrong'), 'Incompatible');
        await writeFile(objectPath, corrupt);
        rejected(check(), 'Integrity');
        await rm(objectPath);
        rejected(check(), 'Read(NotFound)');
        await writeFile(join(store, 'manifest.json'), JSON.stringify({ ...manifest, graphSchemaVersion: '1' }));
        rejected(check(), 'Format');
      }
    });
  }
}
