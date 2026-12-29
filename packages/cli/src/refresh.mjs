import { leaf } from './refresh/hot.mjs';
import { component } from './refresh/signature.mjs';
import { lstatSync, readFileSync, realpathSync } from 'node:fs';
import { dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { projectRoot } from './common.mjs';
import { digest } from './graph-files.mjs';

export const runtime = fileURLToPath(new URL('./refresh/runtime.mjs', import.meta.url));
export const shared = {
  react: fileURLToPath(new URL('./refresh/react.cjs', import.meta.url)),
  'react/jsx-runtime': fileURLToPath(new URL('./refresh/jsx.cjs', import.meta.url)),
};

export function bootstrap(mobile) {
  const init = "import {start} from 'spinon:refresh';\n";
  return init + (mobile
    ? "import {createAppRoot} from 'spinon:host'; start(createAppRoot(globalThis.spinon, true, 'data-spinon-source'), run => run());"
    : "import {createRoot} from 'react-dom/client'; import {flushSync} from 'react-dom'; start(createRoot(document.getElementById('app')), flushSync);");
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
    const info = component(source, id) ?? leaf(source, id);
    if (!info) return false;
    pending.add(path);
    const children = info.imports.map(dep => resolve(dirname(path), dep.file));
    const file = { id, source, children, hook: info.hook, named: info.named, hot:info.hot };
    files.set(path, file);
    const signatures = [];
    for (const [i, child] of children.entries()) {
      if (!visit(child)) return false;
      const target = files.get(child);
      const dependency = info.imports[i];
      if (dependency.utility) {
        if (!target.hot?.names.includes(dependency.utility)) return false;
      } else if (target.hot) return false;
      else if (dependency.hook) {
        if (dependency.hook !== target.hook || dependency.named !== target.named) return false;
        signatures.push([target.id, target.key]);
      } else if (target.hook) return false;
    }
    // 하위 훅의 상태가 달라지면 상위 훅과 사용 컴포넌트의 서명도 달라진다.
    file.key = signatures.length ? digest(JSON.stringify([info.key, signatures])) : info.key;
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
  const hot=new Map();
  const modules=[];
  for (const [path, file] of files) {
    const index = ids.length;
    sources.set(path, file.source);
    ids.push([file.id, file.key, file.children.map(child => files.get(child).id)]);
    if (file.hook) continue;
    const specifier = 'spinon:component-' + index;
    aliases.set(specifier, path);
    if (file.hot) {
      hot.set(path,file.hot);
      imports.push('import * as M'+index+' from '+JSON.stringify(specifier)+';');
      modules.push('['+JSON.stringify(file.id)+',M'+index+']');
      continue;
    }
    imports.push('import C' + index + ' from ' + JSON.stringify(specifier) + ';');
    families.push('[C' + index + ',' + JSON.stringify(file.id) + ',' + JSON.stringify(file.key) + ']');
  }
  const entry = imports.join('\n') + '\nglobalThis.__spinonRefresh.accept([' + families.join(',') + '],['+modules.join(',')+']);';
  return { entry, aliases, sources, hot, key: digest(JSON.stringify(ids)) };
}

export function devCompiler(compile, dir, platform, bundler, renderer, webButtonTaps) {
  dir = projectRoot(dir);
  // 교체 대상과 입력 일치 여부를 확인하는 호출자에게 마지막 인자로 같은 모듈 정보를 전달한다.
  const build = part => {
    const options = part ?? (renderer === 'document' ? { inspect:true } : undefined);
    return compile(dir,platform,'development',bundler,false,renderer,
      webButtonTaps===undefined ? options : {...options,webButtonTaps});
  };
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
