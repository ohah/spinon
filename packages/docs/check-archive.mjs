// 전체 Git 이력이 있는 체크아웃에서만 실행한다. 사이트를 만들 때는 저장한 목록만 사용한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import entries from './archive-links.json' with { type: 'json' };

const root = fileURLToPath(new URL('../../', import.meta.url));
function git(...args) {
  return execFileSync('git', args, { cwd: root, maxBuffer: 16 * 1024 * 1024 });
}

function read(commit, name) {
  assert.match(name, /^(?:spec|plan|tools|crates|platforms|tests)\/[\w./-]+$/);
  assert.ok(name.split('/').every(part => part && part !== '.' && part !== '..'));
  const entry = git('ls-tree', commit, '--', name).toString();
  assert.match(entry, /^100(?:644|755) blob [0-9a-f]{40}\t[^\n]+\n$/);
  assert.equal(entry.split('\t')[1], name + '\n');
  return git('cat-file', 'blob', commit + ':' + name);
}

const commits = new Set();
const pages = new Set();
let links = 0;
let occurrences = 0;
let lines = 0;
for (const { page, commit, links: refs } of entries) {
  assert.match(commit, /^[0-9a-f]{40}$/);
  assert.match(page, /^spec\/internal\/evidence\/.+\.md$/);
  assert.ok(!pages.has(page) && refs.length);
  pages.add(page);
  if (!commits.has(commit)) {
    git('merge-base', '--is-ancestor', commit, 'HEAD');
    commits.add(commit);
  }
  const original = read(commit, page);
  assert.deepEqual(readFileSync(root + page), original, page);
  const keys = new Set();
  for (const [url, target, count] of refs) {
    assert.ok(!keys.has(url) && original.includes(url), page + ' ' + url);
    keys.add(url);
    assert.ok(Number.isSafeInteger(count) && count > 0);
    const [name, fragment, ...rest] = target.split('#');
    assert.equal(rest.length, 0);
    const content = read(commit, name);
    const range = /:(\d+)(?:-(\d+))?$/.exec(url);
    if (range) {
      const [, start, end = start] = range;
      const length = content.toString().replace(/\n$/, '').split('\n').length;
      assert.ok(+start >= 1 && +start <= +end && +end <= length, target);
      assert.equal(fragment, 'L' + start + (range[2] ? '-L' + end : ''));
      lines++;
    } else if (fragment !== undefined) {
      assert.ok(url.endsWith('#' + fragment));
      const headings = content.toString().split('\n').filter(line => /^#{1,6} /.test(line));
      assert.equal(headings.filter(line => line.replace(/^#+ /, '').replaceAll(' ', '-') === fragment).length, 1);
    } else {
      assert.ok(!url.includes('#'));
    }
    occurrences += count;
    links++;
  }
}
console.log(JSON.stringify({ commits: commits.size, pages: pages.size, links, occurrences, lines }));
