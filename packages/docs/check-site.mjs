// 기본 /spinon/ 빌드의 정적 링크를 검사한다. 외부 요청이나 브라우저 실행은 하지 않는다.
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const site = resolve(root, process.env.SPINON_DOC_OUT_DIR || 'packages/docs/build/site');
const origin = 'http://localhost';
const base = '/spinon/';
const ids = new Map();
const refs = [];
let local = 0;
let repository = 0;
let absent = 0;
function within(dir, name) {
  const path = resolve(dir, name);
  const rel = relative(dir, path);
  assert.ok(rel !== '..' && !rel.startsWith('..' + sep), name);
  assert.ok(existsSync(path), name);
  return path;
}
for (const page of ['index.html', 'STATUS.html', 'api/index.html', 'roadmap.html']) within(site, page);
for (const name of readdirSync(site, {recursive: true})) {
  if (!name.endsWith('.html')) continue;
  const html = readFileSync(resolve(site, name), 'utf8');
  ids.set(name, new Set([...html.matchAll(/\sid="([^"]+)"/g)].map(m => m[1])));
  absent += html.split('현재 기록에 없는 경로 ').length - 1;
  for (const [, href] of html.matchAll(/<a\s+[^>]*?href="([^"]*)"/g)) {
    const url = new URL(href.replaceAll('&amp;', '&'), origin + base + name);
    if (url.origin === origin) {
      assert.ok(url.pathname.startsWith(base), name + ' ' + href);
      const file = decodeURIComponent(url.pathname.slice(base.length)) + (url.pathname.endsWith('/') ? 'index.html' : '');
      within(site, file);
      if (url.hash && file.endsWith('.html')) refs.push([name, file, decodeURIComponent(url.hash.slice(1))]);
      local++;
    } else if (url.origin === 'https://github.com') {
      const found = /^\/ohah\/spinon\/(?:blob|tree)\/main\/(.*)/.exec(url.pathname);
      if (found) {
        within(root, decodeURIComponent(found[1]));
        repository++;
      }
    }
  }
}
for (const [name, file, id] of refs) assert.ok(ids.get(file)?.has(id), name + ' → ' + file + '#' + id);
console.log(JSON.stringify({pages: ids.size, local, repository, fragments: refs.length, absent}));
