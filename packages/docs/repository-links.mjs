import { realpathSync, statSync } from 'node:fs';
import path from 'node:path';
import archives from './archive-links.json' with { type: 'json' };
import { noticePath } from './notices.mjs';

const repository = 'https://github.com/ohah/spinon';

// 현재 트리에서 동명의 파일을 찾더라도 당시 인용한 행과 파일은 그대로 유지한다.
const pinned = new Map(archives.map(({ page, commit, links }) => [
  page, new Map(links.map(([url, target]) => [url, repository + '/blob/' + commit + '/' + target])),
]));

function relative(root, target) {
  const name = path.relative(root, target);
  if (name === '..' || name.startsWith('..' + path.sep) || path.isAbsolute(name)) {
    throw new Error('저장소 밖의 문서 링크는 허용하지 않습니다.');
  }
  return name.split(path.sep).join('/');
}

function absent(node, file) {
  const url = node.url;
  if (node.type === 'definition' || !file.startsWith('spec/internal/evidence/')) {
    throw new Error(file + '에서 링크 대상을 찾지 못했습니다. ' + url);
  }
  // 과거 실행 기록의 설명을 남기고 로컬 절대 경로는 웹에 노출하지 않는다.
  const shown = url.startsWith('/') && !url.startsWith('/spinon/') ? path.basename(url) : url;
  node.type = 'emphasis';
  node.children ??= [{ type: 'text', value: node.alt ?? '' }];
  node.children.push({ type: 'text', value: ' (현재 기록에 없는 경로 ' + shown + ')' });
  delete node.url;
  delete node.alt;
}

function rewrite(node, file, root, raw = false) {
  const url = node.url;
  if (!url || /^(?:[a-z][a-z\d+.-]*:|[?#]|\/\/)/i.test(url)) return;
  const [, pathname, suffix] = /^([^?#]+)(.*)$/.exec(url);
  const page = relative(root, file);
  const archived = page.startsWith('spec/internal/evidence/');
  if (archived && node.type === 'link') {
    const original = pinned.get(page)?.get(url);
    if (original) {
      node.url = original;
      return;
    }
  }
  let dest = decodeURIComponent(pathname);
  if (dest.startsWith('/')) {
    if (!archived) return;
    if (!dest.startsWith('/spinon/')) return absent(node, page);
    // 일부 옛 기록에는 배포 당시의 기본 경로와 HTML 확장자가 포함돼 있다.
    const site = dest.slice('/spinon/'.length);
    dest = path.relative(path.dirname(file), path.resolve(root, /^(spec|plan)\//.test(site) ? site : 'spec/' + site));
  }
  let target = path.resolve(path.dirname(file), dest);
  const rel = path.relative(root, target);
  if (archived && (rel === '..' || rel.startsWith('..' + path.sep))) return absent(node, page);
  if (archived && target.endsWith('.html') && !statSync(target, { throwIfNoEntry: false })) {
    target = target.slice(0, -5) + '.md';
    dest = path.relative(path.dirname(file), target);
  }
  const name = relative(root, target);
  const stat = statSync(target, { throwIfNoEntry: false });
  if (!stat) return absent(node, page);
  relative(realpathSync(root), realpathSync(target));
  const lines = /^#L\d+(?:-L\d+)?$/.test(suffix);
  if (node.type === 'image' || (!raw && !lines && name.startsWith('spec/') && /\.mdx?$/i.test(name) && stat.isFile())) {
    if (pathname.startsWith('/spinon/')) node.url = dest.split(path.sep).join('/') + suffix;
    if (node.type === 'image' && !/^\.{1,2}\//.test(node.url)) node.url = './' + node.url;
    return;
  }
  const kind = stat.isDirectory() ? 'tree' : 'blob';
  const encoded = name.split('/').map(encodeURIComponent).join('/');
  const plain = lines && name.endsWith('.md') ? '?plain=1' : '';
  node.url = repository + '/' + kind + '/main/' + encoded + plain + suffix;
}

export function prepareLinks(tree, file, root) {
  function visit(node) {
    if (['link', 'definition', 'image'].includes(node.type)) rewrite(node, file, root);
    if (node.type === 'code' && node.lang === 'rust,ignore') node.lang = 'rust';
    node.children?.forEach(visit);
  }
  visit(tree);
  return tree;
}

// Rspress 2.0.22의 내장 링크 검사는 사용자 변환기보다 먼저 실행된다.
// 파싱된 노드에서 저장소 링크만 먼저 해석하고 문서 경로 검사는 그대로 둔다.
export function repositoryLinks({ root }) {
  const parse = this.parser;
  this.parser = (source, file) => prepareLinks(parse(source, file), file.path, root);
}

// 옛 근거에는 Markdown과 함께 직접 작성한 a 태그도 있다.
// HTML 파싱 뒤 실제 링크만 보고 코드 블록 속 예시는 건드리지 않는다.
export function archiveAnchors({ root, noticeBase }) {
  return (tree, file) => {
    const page = relative(root, file.path);
    const versionPage = noticeBase && page === 'spec/versions.md';
    if (!versionPage && !page.startsWith('spec/internal/evidence/')) return;
    const ids = new Set();
    const links = [];
    function visit(node) {
      if (node.properties?.id) ids.add(node.properties.id);
      if (node.tagName === 'a' && node.properties.href) links.push(node);
      node.children?.forEach(visit);
    }
    visit(tree);
    for (const node of links) {
      const href = node.properties.href;
      // 텍스트 원문은 Rspress의 문서 경로 검사가 끝난 뒤 생성한다.
      if (versionPage) {
        const prefix = repository + '/blob/main/';
        const notice = href.startsWith(prefix) && noticePath(href.slice(prefix.length));
        if (notice) node.properties.href = noticeBase + notice;
        continue;
      }
      if (href.startsWith('#')) {
        const id = decodeURIComponent(href.slice(1));
        if (!ids.has(id)) {
          const matches = [...ids].filter(key => key.replace(/-+/g, '-') === id);
          if (matches.length === 1) node.properties.href = '#' + matches[0];
        }
        continue;
      }
      if (/^(?:[a-z][a-z\d+.-]*:|\/\/)/i.test(href)) continue;
      if (href.startsWith('/') && !href.startsWith('/spinon/')) continue;
      // Rspress가 이미 연결한 페이지는 두고 같은 확장자의 HTML 검사 입력만 원문으로 연결한다.
      if (href.startsWith('/spinon/') && !/^\/spinon\/(?:spec|plan)\//.test(href) &&
          /\.html(?:[?#]|$)/.test(href)) {
        const source = path.resolve(root, 'spec', decodeURIComponent(href.slice(8).split(/[?#]/)[0]));
        relative(root, source);
        if (!statSync(source, { throwIfNoEntry: false })) continue;
      }
      const link = { type: 'link', url: href, children: node.children };
      rewrite(link, file.path, root, true);
      if (link.type === 'emphasis') {
        node.tagName = 'em';
        delete node.properties.href;
      } else {
        node.properties.href = link.url;
      }
    }
  };
}
