import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { createHash } from 'node:crypto';

const cli = fileURLToPath(new URL('bundle.mjs', import.meta.url));
const build = (cwd, dir, mode) => execFileSync(process.execPath, [cli, dir, mode],
  {cwd, stdio: 'pipe', timeout: 30000});

test('개발·프로덕션 카운터는 실행 위치와 무관하게 한 대상당 한 JS를 만든다', () => {
  const temp = mkdtempSync(join(tmpdir(), 'spinon-counter-'));
  try {
    const load = (dir, file) => readFileSync(join(dir, file), 'utf8');
    const hashes = new Set();
    for (const mode of ['development', 'production']) {
      const a = join(temp, mode), b = a + '-repeat';
      build(process.cwd(), a, mode);
      build(temp, b, mode);
      assert.deepEqual(readdirSync(a).sort(), ['index.html','mobile.js','renderer.inc','report.json','web.js']);
      for (const file of readdirSync(a)) assert.equal(load(a, file), load(b, file));
      const report = JSON.parse(load(a, 'report.json'));
      assert.equal(report.mode, mode);
      for (const name of ['mobile', 'web']) {
        const code = load(a, name + '.js');
        const hash = createHash('sha256').update(code).digest('hex');
        assert.equal(hash, report[name].sha256);
        hashes.add(hash);
        if (name === 'mobile') {
          assert.equal(load(a,'renderer.inc'), 'static constexpr char kRenderer[] = R"SPINON(' + code + ')SPINON";\n');
          assert.equal(code.includes('resolveEventTimeStamp: () => -1.1'), mode === 'development');
        }
      }
      assert.throws(() => build(temp, a, mode), /EEXIST/);
    }
    assert.equal(hashes.size, 4);
    assert.throws(() => build(temp, join(temp, 'unknown'), 'unknown'), /지원하지 않는 빌드 모드/);
  } finally {
    rmSync(temp, {recursive: true, force: true});
  }
});
