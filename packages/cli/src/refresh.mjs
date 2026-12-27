import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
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
export function signature(source) {
  let tree;
  try { tree = parse(source, { sourceType: 'module', plugins: ['jsx'], createImportExpressions: true }); }
  catch { return null; }
  const bindings = new Set();
  let app;
  for (const n of tree.program.body) {
    if (n.type === 'ImportDeclaration') {
      if (/^\.\.?\/.+\.png$/i.test(n.source.value) && n.specifiers.length === 1 &&
          n.specifiers[0].type === 'ImportDefaultSpecifier') continue;
      if (n.source.value !== 'react') return null;
      for (const item of n.specifiers) {
        if (item.type !== 'ImportSpecifier' || !hooks.has(item.local.name) ||
            item.local.name !== item.imported.name) return null;
        bindings.add(item.local.name);
      }
    } else if (n.type === 'ExportDefaultDeclaration' && n.declaration.type === 'FunctionDeclaration' &&
        n.declaration.id?.name === 'App' && !n.declaration.async && !n.declaration.generator) app = n.declaration;
    else return null;
  }
  if (!app) return null;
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
  return valid ? digest(JSON.stringify(calls)) : null;
}

export function devCompiler(compile, dir, platform, bundler, renderer) {
  const build = part => compile(dir, platform, 'development', bundler, false, renderer, part);
  let host;
  return async () => {
    if (renderer !== 'document') return build();
    let source;
    try { source = readFileSync(join(dir, 'App.jsx'), 'utf8'); }
    catch { return build(); }
    const key = signature(source);
    if (!key) return build();
    host ??= await build({ host: true });
    const bundle = await build({ key, hostCode: host.code, modules: host.modules });
    // 감시 중 다시 저장됐다면 별도 시점의 훅 판정으로 교체하지 않는다.
    if (bundle.appSource !== source) return build();
    delete bundle.appSource;
    return bundle;
  };
}
