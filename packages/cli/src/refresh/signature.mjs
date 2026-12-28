import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import { digest } from '../graph-files.mjs';

const hooks = new Set(['useState', 'useReducer', 'useRef', 'useMemo', 'useCallback', 'useEffect', 'useLayoutEffect']);

const custom = name => /^use[A-Z0-9]/.test(name) && !hooks.has(name);

// 입력과 출력의 이름을 모두 확인해 훅과 컴포넌트를 한 모듈로 오인하지 않는다.
function importedFile(node) {
  const file = node.source.value;
  if (!/^\.\.?\/[^:?#\\\x00-\x1f]+\.[jt]sx?$/.test(file) || node.specifiers.length !== 1 ||
      node.importKind === 'type' || node.attributes?.length) return null;
  const spec = node.specifiers[0];
  const name = spec.local.name;
  const named = spec.type === 'ImportSpecifier' && spec.importKind !== 'type' && spec.imported.name === name;
  if (custom(name) && (named || spec.type === 'ImportDefaultSpecifier')) return { file, hook: name, named };
  if (spec.type === 'ImportDefaultSpecifier' && /^[A-Z]/.test(name) && /x$/.test(file)) return { file };
  if (named && /\.[jt]s$/.test(file) && !hooks.has(name)) return {file,utility:name};
  return null;
}

export function component(source, id) {
  const imports = [];
  const plugins = [];
  if (id.endsWith('x')) plugins.push('jsx');
  if (/\.tsx?$/.test(id)) plugins.push('typescript');
  let tree;
  try { tree = parse(source, { sourceType: 'module', plugins, createImportExpressions: true }); }
  catch { return null; }
  const bindings = new Set();
  let app, named;
  for (const n of tree.program.body) {
    if (n.type === 'ImportDeclaration') {
      if (/^\.\.?\/.+\.png$/i.test(n.source.value) && n.specifiers.length === 1 &&
          n.specifiers[0].type === 'ImportDefaultSpecifier') continue;
      if (n.source.value !== 'react') {
        const dependency = importedFile(n);
        if (!dependency) return null;
        if (dependency.hook) bindings.add(dependency.hook);
        imports.push(dependency);
        continue;
      }
      if (n.importKind === 'type') return null;
      for (const item of n.specifiers) {
        if (item.type !== 'ImportSpecifier' || !hooks.has(item.local.name) ||
            item.local.name !== item.imported.name) return null;
        bindings.add(item.local.name);
      }
    } else if (!app && (n.type === 'ExportDefaultDeclaration' || n.type === 'ExportNamedDeclaration') &&
        n.declaration?.type === 'FunctionDeclaration' && n.declaration.id &&
        !n.declaration.async && !n.declaration.generator) {
      app = n.declaration;
      named = n.type === 'ExportNamedDeclaration';
    } else return null;
  }
  if (!app || (id === 'App.jsx' && app.id.name !== 'App')) return null;
  const hook = custom(app.id.name) ? app.id.name : null;
  if (!hook && (named || !/^[A-Z]/.test(app.id.name))) return null;
  const calls = [];
  let valid = true;
  const sourceOf = node => node && source.slice(node.start, node.end);
  babel.default(tree, {
    noScope: true,
    Identifier({ node, parent }) {
      if (bindings.has(node.name) && parent.type !== 'ImportSpecifier' && parent.type !== 'ImportDefaultSpecifier' &&
          !(parent.type === 'CallExpression' && parent.callee === node)) valid = false;
    },
    ImportExpression() { valid = false; },
    OptionalCallExpression() { valid = false; },
    CallExpression({ node, parent, parentPath }) {
      const fn = node.callee;
      if (fn.type !== 'Identifier') {
        if (fn.computed || /^use[A-Z0-9]/.test(fn.property?.name)) valid = false;
        return;
      }
      if (['require','eval'].includes(fn.name)) valid = false;
      if (!/^use[A-Z0-9]/.test(fn.name)) return;
      const variable = parent.type === 'VariableDeclarator' && parent.init === node;
      const statement = variable ? parentPath.parent : parent;
      if (!bindings.has(fn.name) || !app.body.body.includes(statement) ||
          (!variable && statement.type !== 'ExpressionStatement')) valid = false;
      const init = fn.name === 'useState' || fn.name === 'useRef' ? node.arguments[0] :
        fn.name === 'useReducer' ? node.arguments[1] : null;
      calls.push([fn.name, variable && sourceOf(parent.id), sourceOf(init)]);
    },
  });
  return valid ? { imports, hook, named, key: digest(JSON.stringify([app.id.name, calls])) } : null;
}
