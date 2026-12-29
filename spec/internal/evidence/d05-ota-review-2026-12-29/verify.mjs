import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'

for (const [platform, architecture] of [['android', 'arm64-v8a'], ['ios', 'arm64']]) {
  for (const bundler of ['vite', 'rspack']) {
    const key = platform + '-' + bundler
    const read = suffix => readFileSync(new URL(key + suffix + '.json', import.meta.url))
    function input(side) {
      const bytes = read('-' + side)
      const manifest = JSON.parse(bytes)
      const { snapshotId, applicationId, runtimeId, graphSchemaVersion, target, resources } = manifest
      assert.equal(applicationId, 'net.example.app')
      assert.equal(runtimeId, 'runtime:test')
      assert.equal(graphSchemaVersion, 1)
      assert.deepEqual(target, { platform, architecture })
      assert.deepEqual(resources.map(r => [r.id, r.kind]), [['app.js', 'javascript']])
      const script = resources[0]
      assert.deepEqual(manifest.objects.map(x => x.id), [script.objectId])
      const manifestSha256 = createHash('sha256').update(bytes).digest('hex')
      return { manifest, script, identity: { manifestSha256, snapshotId } }
    }
    const base = input('base')
    const next = input('candidate')
    assert.notEqual(base.identity.snapshotId, next.identity.snapshotId)
    assert.notEqual(base.script.objectId, next.script.objectId)
    for (const group of ['features', 'chunks']) assert.deepEqual(base.manifest[group], next.manifest[group])
    assert.deepEqual(JSON.parse(read('.review')), {
      applicationId: 'net.example.app', architecture, platform, runtimeId: 'runtime:test',
      base: base.identity, candidate: next.identity,
      graphSchemaVersion: 1, ok: true, policy: 'not-assessed', features: {}, chunks: {},
      resources: { 'app.js': { before: base.script, after: next.script } },
    })
    console.log(key, '일치')
  }
}
