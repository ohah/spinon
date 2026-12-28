import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { embeddedAssets } from '../src/embedded.mjs';
import { analysis } from '../src/analysis.mjs';

const cli = fileURLToPath(new URL('../src/main.mjs', import.meta.url));
const run = (...args) => spawnSync(process.execPath, [cli, ...args, '--json'], {
  encoding: 'utf8', timeout: 30000,
  env: { ...process.env, SPINON_V8_DIR: '/nonexistent', ANDROID_SDK_ROOT: '/nonexistent' },
});

test('두 번들러의 세 플랫폼 분석은 출력 원본과 일치하며 네이티브 빌드를 요구하지 않는다', t => {
  const root = mkdtempSync(join(tmpdir(), 'spinon-analysis-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const project = join(root, '한글 앱');
  assert.equal(run('create', project).status, 0);
  const input = join(project, 'App.jsx');
  const source = '// 분석 입력 🍀\n' + readFileSync(input, 'utf8');
  writeFileSync(input, source);
  for (const bundler of ['vite', 'rspack']) {
    for (const platform of ['web', 'android', 'ios']) {
      const out = join(root, platform + '-' + bundler);
      const args = ['analyze', '--project', project, '--platform', platform, '--bundler', bundler, '--out', out];
      const result = run(...args);
      assert.equal(result.status, 0, result.stderr || result.stdout);
      const response = JSON.parse(result.stdout);
      assert.equal(response.command, 'analyze');
      const report = JSON.parse(readFileSync(join(out, 'analysis.json')));
      assert.deepEqual(response.data, report);
      assert.equal(report.schemaVersion, 1);
      assert.equal(Object.hasOwn(report, 'embedded'), false);
      assert.equal(Object.hasOwn(report, 'css'), false);
      assert.equal(report.mode, 'development');
      assert.equal(report.platform, platform);
      assert.equal(report.bundler, bundler);
      assert.equal(report.totals.javascript.count, 1);
      assert.equal(report.totals.sourceMap.count, 1);
      assert.equal(report.totals.html.count, Number(platform === 'web'));
      assert.deepEqual(report.totals.stylesheet, { count: 0, bytes: 0 });
      let total = 0;
      for (const file of report.files) {
        const bytes = readFileSync(join(out, file.name));
        assert.equal(file.bytes, bytes.length);
        assert.equal(file.sha256, createHash('sha256').update(bytes).digest('hex'));
        assert.equal(report.totals[file.kind].bytes, bytes.length);
        total += bytes.length;
      }
      assert.equal(report.bytes, total);
      assert.ok(report.stages.bundleMs > 0 && report.stages.writeMs > 0);
      const map = JSON.parse(readFileSync(join(out, 'app.js.map')));
      assert.equal(map.sourcesContent[map.sources.indexOf('App.jsx')], source);
      assert.equal(run(...args).status, 3);
      assert.deepEqual(JSON.parse(readFileSync(join(out, 'analysis.json'))), report);
    }
  }
  assert.equal(run('analyze', '--project', project).status, 2);
  assert.equal(run('analyze', '--bundler', 'unknown', '--project', project, '--out', root).status, 2);
  writeFileSync(input, 'export default function App( {');
  const bad = join(root, 'bad');
  assert.equal(run('analyze', '--project', project, '--out', bad).status, 6);
  assert.equal(existsSync(bad), false);
});

test('시간 오류·중복 이름·알 수 없는 파일·정수 범위 초과를 거부한다', () => {
  const file = { name: 'app.js', kind: 'javascript', bytes: 2, sha256: '0'.repeat(64) };
  const build = { bundler: 'vite', mode: 'development', platform: 'web', files: [file], bundleMs: 1, writeMs: 2 };
  for (const edit of [
    { bundleMs: Infinity }, { writeMs: -1 }, { files: [file, file] }, { files: [{ ...file, bytes: -1 }] },
    { files: [{ ...file, kind: 'constructor' }] }, { files: [{ ...file, sha256: '0' }] },
    { files: [file, { ...file, name: 'large.js', bytes: Number.MAX_SAFE_INTEGER }] },
  ]) assert.throws(() => analysis({ ...build, ...edit }), TypeError);
});

test('문서 분석은 실제 CSS와 PNG 문자열의 UTF-8 위치를 세고 주석과 잘못된 URL을 제외한다', () => {
  const png = readFileSync(new URL('../../../assets/spinon-icon-192.png', import.meta.url));
  const url = 'data:image/png;base64,' + png.toString('base64');
  const css = '/* 🍀 한글 */\r\nbutton { color: red; }';
  const html = '<title>한글</title><style>' + css + '</style>';
  const code = [
    '/* "' + url + '" */',
    'const x = ["🍀", "앞' + url + '", "' + url + '=", "data:image/png;base64,YWJj",',
    '"' + url + '", "🐧", ' + JSON.stringify(url) + '];',
  ].join('\n');
  const report = { platform: 'web' };
  const result = embeddedAssets({ code, html, css, report });
  const byteCode = Buffer.from(code);
  const byteHtml = Buffer.from(html);
  assert.deepEqual(result.totals, {
    stylesheet: { count: 1, bytes: Buffer.byteLength(css), contentBytes: Buffer.byteLength(css) },
    image: { count: 2, bytes: url.length * 2, contentBytes: png.length * 2 },
  });
  assert.deepEqual(result.files.map(f => f.offset), [
    byteHtml.indexOf(css), byteCode.indexOf('"' + url + '", "🐧"') + 1, byteCode.lastIndexOf(url),
  ]);
  for (const entry of result.files) {
    const bytes = entry.owner === 'index.html' ? byteHtml : byteCode;
    const part = bytes.subarray(entry.offset, entry.offset + entry.bytes);
    const source = entry.kind === 'image' ? png : Buffer.from(css);
    assert.equal(entry.sha256, createHash('sha256').update(part).digest('hex'));
    assert.equal(entry.contentSha256, createHash('sha256').update(source).digest('hex'));
  }
  assert.ok(!JSON.stringify(result).includes('data:image'));
  assert.ok(!JSON.stringify(result).includes('한글'));
  assert.throws(() => embeddedAssets({ code, html, css: '다른 스타일', report }), TypeError);
  assert.throws(() => embeddedAssets({ code: '/* ' + url, html, css, report }), TypeError);
  assert.deepEqual(embeddedAssets({ code: '', css: '', report }).files, []);
});

test('문서 앱의 analyze 응답과 분석 파일은 같은 스타일과 이미지를 중복 합산 없이 보여 준다', t => {
  const root = mkdtempSync(join(tmpdir(), 'spinon-inline-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const project = fileURLToPath(new URL('../examples/feed', import.meta.url));
  for (const [platform, bundler] of [['web', 'vite'], ['android', 'rspack']]) {
    const out = join(root, platform);
    const result = run('analyze', '--project', project, '--platform', platform, '--bundler', bundler, '--out', out);
    assert.equal(result.status, 0, result.stderr || result.stdout);
    const report = JSON.parse(result.stdout).data;
    assert.deepEqual(report, JSON.parse(readFileSync(join(out, 'analysis.json'))));
    assert.equal(report.embedded.totals.stylesheet.bytes, readFileSync(join(project, 'App.css')).length);
    assert.equal(report.css.sourceSha256,report.embedded.files[0].contentSha256);
    assert.ok(report.css.rules.some(r=>r.type==='style'));
    assert.equal(report.embedded.totals.image.count, 1);
    assert.deepEqual(report.embedded.files.map(f => f.owner),
      [platform === 'web' ? 'index.html' : 'shell.html', 'app.js']);
    assert.equal(report.bytes, report.files.reduce((sum, f) => sum + readFileSync(join(out, f.name)).length, 0));
  }
});
