// 기본 빌드와 버전별 빌드의 정적 링크를 검사한다. 외부 요청이나 브라우저 실행은 하지 않는다.
import archives from './archive-links.json' with { type: 'json' };
import assert from 'node:assert/strict';
import {noticeSnapshot,verifyNotices} from './notices.mjs';
import {base as versionBase, version} from './version-site.mjs';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const site = resolve(root, process.env.SPINON_DOC_OUT_DIR || 'packages/docs/build/site');
const origin = 'http://localhost';
const base = process.env.SPINON_DOC_BASE ?? '/spinon/';
assert.match(base,/^\/(?:[a-zA-Z0-9._-]+\/)*$/);
assert.equal(new URL(base,origin).pathname,base);
const ids = new Map();
const refs = [];
let local = 0;
let repository = 0;
let absent = 0;
let historical = 0;
const expected = new Map();
for (const { page, commit, links } of archives) {
  const file = page.slice('spec/'.length, -3) + '.html';
  for (const [, target, count] of links) {
    const key = file + ' ' + new URL('https://github.com/ohah/spinon/blob/' + commit + '/' + target).href;
    expected.set(key, (expected.get(key) ?? 0) + count);
  }
}
function within(dir, name) {
  const path = resolve(dir, name);
  const rel = relative(dir, path);
  assert.ok(rel !== '..' && !rel.startsWith('..' + sep), name);
  assert.ok(existsSync(path), name);
  return path;
}
for (const page of ['index.html', 'STATUS.html', 'api/index.html', 'roadmap.html', 'versions.html']) within(site, page);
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
      const key = name.split(sep).join('/') + ' ' + url.href;
      if (expected.has(key)) {
        expected.set(key, expected.get(key) - 1);
        historical++;
      }
      const found = /^\/ohah\/spinon\/(?:blob|tree)\/main\/(.*)/.exec(url.pathname);
      if (found) {
        within(root, decodeURIComponent(found[1]));
        repository++;
      }
    }
  }
}
for (const [key, remaining] of expected) assert.equal(remaining, 0, key);
for (const [name, file, id] of refs) assert.ok(ids.get(file)?.has(id), name + ' → ' + file + '#' + id);
if(base===versionBase){
  const notices=noticeSnapshot(root,version);
  verifyNotices(site,notices);
  const page=readFileSync(within(site,'versions.html'),'utf8');
  for(const name of notices.keys()){
    if(name!=='index.json')assert.ok(page.includes('href="'+base+'notices/'+name+'"'),name);
  }
  const status=JSON.parse(readFileSync(within(site,'status.json'),'utf8'));
  assert.deepEqual(Buffer.from(status.content,'base64'),readFileSync(resolve(root,'spec/STATUS.md')));
}
{
  const search=readdirSync(within(site,'static')).filter(name=>/^search_index\.ko\..+\.json$/.test(name));
  assert.equal(search.length,1);
  const index=JSON.parse(readFileSync(within(site,'static/'+search[0]),'utf8'));
  for(const {routePath} of index){
    assert.match(routePath,/^\/(?!\/)/);
    const file=decodeURIComponent(routePath.slice(1))+(routePath.endsWith('/')?'index.html':'');
    assert.ok(ids.has(file),routePath);
  }
  assert.ok(index.some(item=>item.title==='스피논 문서 버전'&&item.content.includes('마이그레이션')));
}
for(const name of ['roadmap.html','c12-4-runtime-evidence.html','versions.html','index.html']){
  const html=readFileSync(within(site,name),'utf8');
  for(const [,src] of html.matchAll(/<(?:script|img|link)\s+[^>]*?(?:src|href)="([^"]*)"/g)){
    const url=new URL(src,origin+base+name);
    if(url.origin!==origin)continue;
    assert.ok(url.pathname.startsWith(base),name+' '+src);
    within(site,decodeURIComponent(url.pathname.slice(base.length)));
  }
}
// 별도 공개한 두 캡처가 원본 기록과 같은지도 대조한다.
const captures=readFileSync(within(site,'c12-4-runtime-evidence.html'),'utf8');
const pairs=[...captures.matchAll(/href="https:\/\/github\.com\/ohah\/spinon\/blob\/main\/(spec\/internal\/evidence\/[^"]+\.png)"><img src="([^"]+)"/g)];
assert.equal(pairs.length,2);
for(const [,source,url] of pairs){
  assert.ok(url.startsWith(base));
  assert.deepEqual(readFileSync(within(site,url.slice(base.length))),readFileSync(within(root,source)));
}
console.log(JSON.stringify({pages: ids.size, local, repository, fragments: refs.length, historical, absent}));
