import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import { digest } from './graph-files.mjs';

const prefix = 'data:image/png;base64,';
const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);

// 번들러가 생성한 완전한 문자열만 읽는다. 소스맵과 주석의 사본은 제외한다.
function imageLiterals(code,sourceType) {
  if (!code.includes(prefix)) return [];
  const images = [];
  let tree;
  try { tree = parse(code, { sourceType, attachComment: false }); }
  catch { throw new TypeError('내장 이미지를 분석할 JS 번들을 읽을 수 없습니다.'); }
  function collect({ node }) {
    const value = node.value;
    if (!value.startsWith(prefix) || code.slice(node.start + 1, node.end - 1) !== value) return;
    const base64 = value.slice(prefix.length);
    const content = Buffer.from(base64, 'base64');
    if (!content.subarray(0, signature.length).equals(signature) || content.toString('base64') !== base64) return;
    images.push({ start: node.start + 1, value, content });
  }
  babel.default(tree, { noScope: true, StringLiteral: collect, DirectiveLiteral: collect });
  return images.sort((a, b) => a.start - b.start);
}

export function embeddedAssets({ code, html, shell, css, report, chunks }) {
  const files = [];
  const totals = {
    stylesheet: { count: 0, bytes: 0, contentBytes: 0 },
    image: { count: 0, bytes: 0, contentBytes: 0 },
  };
  function add(owner, kind, offset, value, content) {
    const bytes = Buffer.byteLength(value);
    const contentBytes = content.length;
    files.push({ owner, kind, offset, bytes, sha256: digest(value), contentBytes, contentSha256: digest(content) });
    totals[kind].count++;
    totals[kind].bytes += bytes;
    totals[kind].contentBytes += contentBytes;
  }
  if (css) {
    const web = report.platform === 'web';
    const page = web ? html : shell;
    const tag = '<style>';
    const start = page.indexOf(tag) + tag.length;
    if (start < tag.length || !page.startsWith(css + '</style>', start)) {
      throw new TypeError('문서에 삽입된 스타일의 위치를 확인할 수 없습니다.');
    }
    add(web ? 'index.html' : 'shell.html', 'stylesheet',
      Buffer.byteLength(page.slice(0, start)), css, Buffer.from(css));
  }
  // AST는 UTF-16 인덱스를 준다. 각 구간을 한 번만 읽어 UTF-8 바이트 위치로 바꾼다.
  for (const [owner,source] of chunks ?? [['app.js',code]]) {
    let cursor = 0;
    let offset = 0;
    for (const { start, value, content } of imageLiterals(source,chunks?'module':'script')) {
      offset += Buffer.byteLength(source.slice(cursor, start));
      add(owner, 'image', offset, value, content);
      cursor = start + value.length;
      offset += value.length;
    }
  }
  return { files, totals };
}
