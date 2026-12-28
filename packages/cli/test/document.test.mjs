import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { compile, writeBundle } from '../src/bundle.mjs';

function project(t) {
  const dir = mkdtempSync(join(tmpdir(), 'spinon-document-'));
  t.after(() => rmSync(dir, {recursive:true, force:true}));
  writeFileSync(join(dir,'App.jsx'),readFileSync(new URL('../examples/document/App.jsx',import.meta.url)));
  return dir;
}

test('저장소 밖의 문서 앱도 두 번들러에서 같은 셸과 다른 진입점을 사용한다', async t => {
  const dir = project(t);
  writeFileSync(join(dir,'App.css'),'/* </body></html> */ button { color: blue; }');
  for (const bundler of ['vite','rspack']) {
    const get = platform => compile(dir,platform,'production',bundler,false,'document');
    const web = await get('web');
    const mobile = await get('android');
    assert.equal(web.shell,mobile.shell);
    assert.match(web.html,/<main id="app"><\/main><script src="\.\/app.js"><\/script>/);
    assert.match(mobile.shell,/button \{ color: blue; \}/);
    assert.doesNotMatch(mobile.shell,/<script/);
    assert.match(mobile.code,/createAppRoot/);
    assert.doesNotMatch(mobile.code,/createButtonRoot/);
    assert.equal(mobile.report.renderer,'document');
    const output = join(dir,bundler);
    writeBundle(output,mobile);
    assert.equal(readFileSync(join(output,'shell.html'),'utf8'),mobile.shell);
    assert.deepEqual(mobile.report.files.map(f => f.name),['app.js','app.js.map','shell.html']);
  }
});

test('개발용 문서 그래프, CSS 태그 탈출, 깨진 UTF-8과 링크는 거절한다', async t => {
  const dir = project(t);
  const css = join(dir,'App.css');
  const build = graph => compile(dir,'ios','production','vite',graph,'document');
  await assert.rejects(compile(dir,'web','development','vite',true,'document'),{code:'USAGE'});
  await assert.rejects(compile(dir,'ios','development','vite',true,'document'),{code:'USAGE'});
  for (const value of ['x</StYlE ><script>', 'a\0b', Buffer.from([0xff]), 'x'.repeat(1048576)]) {
    writeFileSync(css,value);
    await assert.rejects(build(false),{code:'PROJECT'});
  }
  rmSync(css);
  symlinkSync(join(dir,'App.jsx'),css);
  await assert.rejects(build(false),{code:'PROJECT'});
});

test('문서 앱의 로컬 PNG는 웹과 모바일의 단일 JS에 원본 바이트로 들어간다', async t => {
  const dir = project(t);
  const png = readFileSync(new URL('../../../assets/spinon-icon-192.png',import.meta.url));
  writeFileSync(join(dir, 'icon.png'), png);
  writeFileSync(join(dir, 'App.jsx'), "import icon from './icon.png'; export default () => <img src={icon} />;");
  for (const bundler of ['vite','rspack']) {
    for (const platform of ['web','android','ios']) {
      const result = await compile(dir,platform,'production',bundler,false,'document');
      assert.ok(result.code.includes('data:image/png;base64,' + png.toString('base64')));
      assert.equal(result.report.files.some(f => f.name.endsWith('.png')),false);
    }
  }
});

test('문서 목록은 두 번들러와 세 플랫폼에서 저장소 밖의 앱에도 연결된다', async t => {
  const dir = project(t);
  writeFileSync(join(dir,'App.jsx'),readFileSync(new URL('../examples/list/App.jsx',import.meta.url)));
  for (const bundler of ['vite','rspack']) {
    for (const platform of ['web','android','ios']) {
      const result = await compile(dir,platform,'production',bundler,false,'document');
      assert.match(result.code,/16,777,215px/);
      assert.equal(result.code.includes('data-spinon-viewport'),platform !== 'web');
    }
  }
});
