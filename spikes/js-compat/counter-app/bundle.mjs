import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { bundle } from '../bundle.mjs';

const out = resolve(process.argv[2]);
const mode = process.argv[3] ?? 'production';
// Vite가 출력하는 소스 경로 주석의 기준을 고정한다.
process.chdir(fileURLToPath(new URL('..', import.meta.url)));
const mobile = await bundle('renderer.jsx', mode);
const web = await bundle('web.jsx', mode);
for (const {report} of [mobile, web]) {
  const ids = report.modules;
  assert.ok(ids.includes('counter.jsx'));
  assert.ok(ids.includes('node_modules/react/cjs/react.' + mode + '.js'));
  assert.ok(ids.includes('node_modules/scheduler/cjs/scheduler.' + mode + '.js'));
  const opposite = mode === 'development' ? '.production.js' : '.development.js';
  assert.ok(!ids.some(id => id.endsWith(opposite)));
  assert.equal(ids.some(id => id.includes('react-dom/')), report === web.report);
  assert.equal(ids.some(id => id.includes('react-reconciler/')), report === mobile.report);
}
assert.ok(!mobile.code.includes(')SPINON"') && !mobile.code.includes('\0'));
mkdirSync(out);
const save = (file, content) => writeFileSync(resolve(out, file), content, {flag: 'wx'});
save('mobile.js', mobile.code);
save('web.js', web.code);
save('index.html', '<!doctype html><html lang="ko"><meta charset="utf-8"><title>스피논 카운터</title>' +
  '<main id="app"></main><div id="outside">바깥</div><script src="./web.js"></script></html>\n');
save('renderer.inc', 'static constexpr char kRenderer[] = R"SPINON(' + mobile.code + ')SPINON";\n');
save('report.json', JSON.stringify({mode, mobile: mobile.report, web: web.report}, null, 2) + '\n');
console.log(mode, 'mobile.sha256=' + mobile.report.sha256, 'web.sha256=' + web.report.sha256);
