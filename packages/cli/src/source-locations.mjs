import MagicString from 'magic-string';
import { digest } from './graph-files.mjs';

const tags = new Set(['div', 'button', 'span', 'input', 'img', 'p', 'a', 'ul', 'li']);
const attribute = 'data-spinon-source';

// 앱이 전송한 경로는 사용하지 않는다. 현재 빌드가 읽은 원본의 시작 태그만 기록한다.
export function markElements(source, id, file, elements, locations) {
  if (!elements.length || !/^[\p{L}\p{M}\p{N}_. /-]+\.[jt]sx$/u.test(file) ||
      file.length > 240 || file.startsWith('/') || file.split('/').some(s => !s || s === '..')) return;
  const output = new MagicString(source);
  for (const node of elements) {
    const tag = node.name.name;
    if (!tags.has(tag) || node.attributes.some(a => a.name?.name === attribute)) continue;
    const { line, column } = node.loc.start;
    // 같은 위치에서 처리기만 바뀌면 추가 속성 갱신을 만들지 않는다.
    const key = parseInt(digest([file, tag, line, column].join(':')).slice(0, 12), 16);
    if (!key) continue;
    const previous = locations.get(key);
    if (locations.has(key) && (previous?.file !== file || previous.line !== line || previous.column !== column + 1)) {
      locations.set(key, null);
      continue;
    }
    locations.set(key, { file, line, column: column + 1, tag });
    // 스프레드 뒤에 추가해 JSX 속성의 원래 평가 순서를 유지한다.
    output.appendLeft(node.end - (node.selfClosing ? 2 : 1), ' ' + attribute + '="' + key + '"');
  }
  if (!output.hasChanged()) return;
  return { code: output.toString(), map: output.generateMap({ source: id, includeContent: true, hires: true }) };
}

export function resolveLocations(nodes, locations) {
  return nodes.map(({ sourceKey, ...node }) => {
    const entry = locations?.get(sourceKey);
    if (entry && entry.tag === node.tag) {
      const { file, line, column } = entry;
      node.location = { file, line, column };
    }
    return node;
  });
}
