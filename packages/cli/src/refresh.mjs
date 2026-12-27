import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import { lstatSync, readFileSync, realpathSync } from 'node:fs';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { digest } from './graph-files.mjs';

export const runtime = fileURLToPath(new URL('./refresh/runtime.mjs', import.meta.url));
export const shared = {
  react: fileURLToPath(new URL('./refresh/react.cjs', import.meta.url)),
  'react/jsx-runtime': fileURLToPath(new URL('./refresh/jsx.cjs', import.meta.url)),
};

export function bootstrap(mobile) {
  const init = "import {start} from 'spinon:refresh';\n";
  return init + (mobile
    ? "import {createAppRoot} from 'spinon:host'; start(createAppRoot(globalThis.spinon, true), run => run());"
    : "import {createRoot} from 'react-dom/client'; import {flushSync} from 'react-dom'; start(createRoot(document.getElementById('app')), flushSync);");
}

const hooks = new Set(['useState', 'useReducer', 'useRef', 'useMemo', 'useCallback', 'useEffect', 'useLayoutEffect']);

// 외부 모듈의 수명과 사용자 정의 훅을 추측하지 않는다. 모호한 변경은 전체 리로드한다.
function component(source, id) {
  const imports = [];
  const plugins = id.endsWith('.tsx') ? ['jsx','typescript'] : ['jsx'];
  let tree;
  try { tree = parse(source, { sourceType: 'module', plugins, createImportExpressions: true }); }
  catch { return null; }
  const bindings = new Set();
  let app;
  for (const n of tree.program.body) {
    if (n.type === 'ImportDeclaration') {
      if (/^\.\.?\/.+\.png$/i.test(n.source.value) && n.specifiers.length === 1 &&
          n.specifiers[0].type === 'ImportDefaultSpecifier') continue;
      if (/^\.\.?\/[^?#\\\x00-\x1f]+\.([jt]sx)$/.test(n.source.value) && n.specifiers.length === 1 &&
          n.specifiers[0].type === 'ImportDefaultSpecifier' && n.importKind !== 'type' &&
          /^[A-Z]/.test(n.specifiers[0].local.name) && !n.attributes?.length) {
        imports.push(n.source.value);
        continue;
      }
      if (n.source.value !== 'react') return null;
      for (const item of n.specifiers) {
        if (item.type !== 'ImportSpecifier' || !hooks.has(item.local.name) ||
            item.local.name !== item.imported.name) return null;
        bindings.add(item.local.name);
      }
    } else if (n.type === 'ExportDefaultDeclaration' && n.declaration.type === 'FunctionDeclaration' &&
        n.declaration.id && /^[A-Z]/.test(n.declaration.id.name) &&
        !n.declaration.async && !n.declaration.generator) app = n.declaration;
    else return null;
  }
  if (!app || (id === 'App.jsx' && app.id.name !== 'App')) return null;
  const calls = [];
  let valid = true;
  const sourceOf = node => node && source.slice(node.start, node.end);
  babel.default(tree, {
    noScope: true,
    Identifier({ node, parent }) {
      if (bindings.has(node.name) && parent.type !== 'ImportSpecifier' &&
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
  return valid ? { imports, key: digest(JSON.stringify([app.id.name, calls])) } : null;
}

export function signature(source) {
  const info = component(source, 'App.jsx');
  return info && !info.imports.length ? info.key : null;
}

// 실제 프로젝트 안의 고정 파일만 한 번씩 순회한다. 지원 범위를 벗어나면 일반 번들로 돌린다.
export function components(dir) {
  const files = new Map();
  const pending = new Set();
  let bytes = 0;
  function visit(path) {
    if (pending.has(path)) return false;
    if (files.has(path)) return true;
    const local = relative(dir, path);
    if (files.size >= 128 || !local || isAbsolute(local) || local.startsWith('..' + sep) ||
        local.split(sep).includes('node_modules') || realpathSync(path) !== path) return false;
    const stats = lstatSync(path);
    bytes += stats.size;
    if (!stats.isFile() || bytes > 8388608) return false;
    const id = local.split(sep).join('/');
    const source = readFileSync(path, 'utf8');
    const info = component(source, id);
    if (!info) return false;
    pending.add(path);
    const children = info.imports.map(specifier => resolve(dirname(path), specifier));
    files.set(path, { id, key: info.key, source, children });
    for (const child of children) if (!visit(child)) return false;
    pending.delete(path);
    return true;
  }
  try {
    if (!visit(join(dir, 'App.jsx'))) return null;
  } catch (error) {
    if (error.code) return null;
    throw error;
  }
  const ids = [];
  const imports = [];
  const families = [];
  const aliases = new Map();
  const sources = new Map();
  for (const [path, file] of files) {
    const index = ids.length;
    const specifier = 'spinon:component-' + index;
    aliases.set(specifier, path);
    sources.set(path, file.source);
    imports.push('import C' + index + ' from ' + JSON.stringify(specifier) + ';');
    families.push('[C' + index + ',' + JSON.stringify(file.id) + ',' + JSON.stringify(file.key) + ']');
    ids.push([file.id, file.key, file.children.map(child => files.get(child).id)]);
  }
  const entry = imports.join('\n') + '\nglobalThis.__spinonRefresh.accept([' + families.join(',') + ']);';
  return { entry, aliases, sources, key: digest(JSON.stringify(ids)) };
}

export function devCompiler(compile, dir, platform, bundler, renderer) {
  const build = part => compile(dir, platform, 'development', bundler, false, renderer, part);
  let host;
  return async () => {
    if (renderer !== 'document') return build();
    const group = components(dir);
    if (!group) return build();
    host ??= await build({ host: true });
    const bundle = await build({ ...group, hostCode: host.code, modules: host.modules });
    // 감시 중 다시 저장됐다면 별도 시점의 훅 판정으로 교체하지 않는다.
    if (!bundle.refresh) return build();
    return bundle;
  };
}
