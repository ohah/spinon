import MagicString from 'magic-string';
import { digest } from './graph-files.mjs';

const tags = new Set(['div', 'button', 'span', 'input', 'img', 'p', 'a', 'ul', 'li']);
const attribute = 'data-spinon-source';

const modified = new WeakMap();

function redefinesFactory(binding) {
  if (modified.has(binding)) return modified.get(binding);
  const changed = binding.referencePaths.some(ref => {
    const member = ref.parentPath;
    if (!member.isMemberExpression() || ref.key !== 'object') return false;
    if (!member.node.computed && member.node.property.name !== 'createElement') return false;
    const parent = member.parentPath;
    return (parent.isAssignmentExpression() && member.key === 'left') ||
      parent.isUpdateExpression() || parent.isUnaryExpression({ operator: 'delete' });
  });
  modified.set(binding, changed);
  return changed;
}

// 이름만 같은 함수나 인자로 가려진 가져오기를 React로 간주하지 않는다.
export function isElementCall(path) {
  const { callee, arguments: [tag, props] } = path.node;
  if (tag?.type !== 'StringLiteral' || !tags.has(tag.value)) return false;
  const member = callee.type === 'MemberExpression';
  if (member && (callee.computed || callee.property.name !== 'createElement')) return false;
  const name = member ? callee.object : callee;
  if (name.type !== 'Identifier') return false;
  const binding = path.scope.getBinding(name.name);
  // Babel은 기본 가져오기와 이름 가져오기를 라이브 바인딩으로 분류한다.
  if (!binding || binding.constantViolations.length) return false;
  const spec = binding.path;
  const decl = spec.parentPath;
  if (!decl?.isImportDeclaration() || decl.node.source.value !== 'react' ||
      decl.node.importKind === 'type' || spec.node.importKind === 'type') return false;
  if (member) {
    if (!spec.isImportDefaultSpecifier() && !spec.isImportNamespaceSpecifier()) return false;
    if (redefinesFactory(binding)) return false;
  } else if (!spec.isImportSpecifier() || spec.node.imported.name !== 'createElement') return false;

  // 호출 인자나 기존 속성을 덮어쓰지 않고 조건 없이 표식을 붙일 수 있는 경우만 허용한다.
  if (!props) return !tag.extra?.parenthesized;
  if (props.type === 'NullLiteral') return true;
  return props.type === 'ObjectExpression' && props.properties.every(p =>
    p.type !== 'SpreadElement' && !p.computed && (p.key.name ?? p.key.value) !== attribute);
}

function markCall(output, [tag, props], key) {
  const entry = '"' + attribute + '":"' + key + '"';
  if (!props) output.appendLeft(tag.end, ',{' + entry + '}');
  else if (props.type === 'NullLiteral') output.overwrite(props.start, props.end, '{' + entry + '}');
  else output.appendLeft(props.start + 1, entry + ',');
}

// 앱이 전송한 경로는 사용하지 않는다. 현재 빌드가 읽은 원본의 태그와 호출만 기록한다.
export function markElements(source, id, file, elements, locations) {
  if (!elements.length || !/^[\p{L}\p{M}\p{N}_. /-]+\.[jt]sx?$/u.test(file) ||
      file.length > 240 || file.startsWith('/') || file.split('/').some(s => !s || s === '..')) return;
  const output = new MagicString(source);
  for (const node of elements) {
    const call = node.type === 'CallExpression';
    const tag = call ? node.arguments[0].value : node.name.name;
    if (!tags.has(tag) || node.attributes?.some(a => a.name?.name === attribute)) continue;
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
    if (call) {
      markCall(output, node.arguments, key);
      continue;
    }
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
