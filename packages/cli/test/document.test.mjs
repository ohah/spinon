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

test('문서가 아닌 진입점, CSS 태그 탈출, 깨진 UTF-8과 링크는 거절한다', async t => {
  const dir = project(t);
  const css = join(dir,'App.css');
  const build = graph => compile(dir,'ios','production','vite',graph,'document');
  await assert.rejects(build(true),{code:'USAGE'});
  for (const value of ['x</StYlE ><script>', 'a\0b', Buffer.from([0xff]), 'x'.repeat(1048576)]) {
    writeFileSync(css,value);
    await assert.rejects(build(false),{code:'PROJECT'});
  }
  rmSync(css);
  symlinkSync(join(dir,'App.jsx'),css);
  await assert.rejects(build(false),{code:'PROJECT'});
});
