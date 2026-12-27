import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

for (const tool of ['vite', 'rspack']) {
  test(tool + ' 분석기의 모든 JS·CSS·이미지·폰트 크기를 원본에서 재계산한다', t => {
    const temp = mkdtempSync(join(tmpdir(), 'spinon-analysis-'));
    t.after(() => rmSync(temp, { recursive: true, force: true }));
    const out = join(temp, tool);
    const result = spawnSync(process.execPath, [join(import.meta.dirname, 'analyze-local-graph.mjs'), tool, 'ios', out],
      { encoding: 'utf8', timeout: 30000 });
    assert.equal(result.status, 0, result.stderr);
    const report = JSON.parse(readFileSync(join(out, 'analysis.json')));
    assert.deepEqual(report, JSON.parse(result.stdout));
    const graph = JSON.parse(readFileSync(join(out, 'manifest.json')));
    assert.equal(report.files.length, graph.resources.length);
    assert.equal(report.totals.javascript.count, graph.chunks.length);
    for (const kind of ['javascript', 'stylesheet', 'image', 'font']) {
      const resources = graph.resources.filter(r => r.kind === kind);
      assert.ok(resources.length);
      let bytes = 0;
      for (const resource of resources) {
        const data = readFileSync(join(out, 'objects', resource.objectId.slice(7)));
        bytes += data.length;
        const hash = createHash('sha256').update(data).digest('hex');
        assert.ok(report.files.some(f => f.sha256 === hash && f.bytes === data.length && f.kind === kind));
      }
      assert.deepEqual(report.totals[kind], { count: resources.length, bytes });
    }
    assert.equal(report.bytes, graph.resources.reduce((n,r) =>
      n + readFileSync(join(out, 'objects', r.objectId.slice(7))).length, 0));
    assert.ok(report.stages.bundleMs > 0 && report.stages.writeMs > 0);
    assert.equal(report.totals.sourceMap.count, 0);
  });
}
