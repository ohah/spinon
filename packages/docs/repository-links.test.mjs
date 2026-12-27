import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { prepareLinks, repositoryLinks } from './repository-links.mjs';

function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'spinon-links-'));
  t.after(() => rmSync(dir, { recursive: true }));
  const root = join(dir, 'source');
  mkdirSync(join(root, 'spec/internal/evidence'), { recursive: true });
  mkdirSync(join(root, 'plan'));
  for (const file of ['plan/검증 표.md', 'spec/STATUS.md', 'spec/a.json', 'spec/img.png']) {
    writeFileSync(join(root, file), '');
  }
  return {root, page: join(root, 'spec/STATUS.md'), archive: join(root, 'spec/internal/evidence/note.md')};
}

const link = url => ({ type: 'link', url, children: [{ type: 'text', value: '원본' }] });

test('저장소 파일과 폴더의 한글과 공백을 한 번만 인코딩하고 쿼리와 조각을 유지한다', t => {
  const {root, page} = fixture(t);
  const nodes = [link('../plan/검증%20표.md?plain=1#예'), link('../plan/'), {type: 'definition', url: 'a.json'}];
  prepareLinks({children: nodes}, page, root);
  const base = 'https://github.com/ohah/spinon/';
  assert.deepEqual(nodes.map(n => n.url), [
    base + 'blob/main/plan/' + encodeURIComponent('검증 표.md') + '?plain=1#예',
    base + 'tree/main/plan',
    base + 'blob/main/spec/a.json',
  ]);
});

test('문서·외부 주소·코드 본문을 보존하고 이미지의 상대 경로와 Rust 언어 표시를 정리한다', t => {
  const {root, page} = fixture(t);
  const tree = {children: [
    link('STATUS.md#첫-문서'), link('#목록'), link('/roadmap.svg'), link('https://example.org/r.md'),
    {type: 'image', url: 'img.png'}, {type: 'code', lang: 'rust,ignore', value: '[예](missing.rs)'},
  ]};
  const before = structuredClone(tree);
  const processor = {parser: () => tree};
  repositoryLinks.call(processor, {root});
  before.children.at(-1).lang = 'rust';
  before.children.at(-2).url = './img.png';
  assert.deepEqual(processor.parser('', {path: page}), before);
});

test('현행 문서의 누락, 저장소 밖 경로와 심볼릭 링크 이탈을 거절한다', t => {
  const {root, page, archive} = fixture(t);
  symlinkSync(join(root, '..'), join(root, 'spec/escape'));
  for (const url of ['missing.md', '../../escape', '%2e%2e/%2e%2e', 'escape']) {
    assert.throws(() => prepareLinks(link(url), page, root), /저장소 밖|찾지 못했/);
  }
  assert.throws(() => prepareLinks(link('../../escape'), archive, root), /저장소 밖/);
});

test('기록의 옛 사이트 경로는 문서로 연결하고 사라진 기록과 이미지는 설명으로 남긴다', t => {
  const {root, archive} = fixture(t);
  const tree = {children: [
    link('/spinon/STATUS.html#약속'), link('../../../../missing.md'), link('/Users/sample/test.txt'),
    {type: 'image', alt: '예전 화면', url: 'missing.png'},
  ]};
  const [page, missing, local, image] = prepareLinks(tree, archive, root).children;
  assert.equal(page.url, '../../STATUS.md#약속');
  assert.equal(missing.children[0].value, '원본');
  assert.equal(image.children[0].value, '예전 화면');
  assert.ok(!JSON.stringify(local).includes('/Users/'));
  for (const item of [missing, local, image]) {
    assert.equal(item.type, 'emphasis');
    assert.equal(item.url, undefined);
    assert.match(item.children.at(-1).value, /현재 기록에 없는 경로/);
  }
});

test('과거 원시 링크와 행 참조는 저장소로, 같은 페이지의 유일한 제목은 해당 위치로 연결한다', async t => {
  const {root, archive} = fixture(t);
  const {archiveAnchors} = await import('./repository-links.mjs');
  const a = href => ({tagName: 'a', properties: {href}, children: []});
  const code = {type: 'text', value: '<a href="not-a-link.json">'};
  const tree = {children: [
    a('/spinon/plan/검증%20표.html'), a('../not-found.log'), a('#교정-가능'),
    a('https://example.org'), {properties: {id: '교정--가능'}}, code,
  ]};
  archiveAnchors({root})(tree, {path: archive});
  assert.ok(tree.children[0].properties.href.endsWith('plan/' + encodeURIComponent('검증 표.md')));
  assert.equal(tree.children[1].tagName, 'em');
  assert.equal(tree.children[1].properties.href, undefined);
  assert.equal(tree.children[2].properties.href, '#교정--가능');
  assert.equal(tree.children[3].properties.href, 'https://example.org');
  assert.equal(code.value, '<a href="not-a-link.json">');
  const lines = prepareLinks(link('../../STATUS.md#L2-L5'), archive, root);
  assert.equal(lines.url, 'https://github.com/ohah/spinon/blob/main/spec/STATUS.md?plain=1#L2-L5');
});
