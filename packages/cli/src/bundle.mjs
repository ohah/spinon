import { createRequire } from 'node:module';
import { lstatSync, readFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { join, relative, isAbsolute, resolve } from 'node:path';
import { createHash } from 'node:crypto';
import { bootstrap, shared, runtime } from './refresh.mjs';
import { leaf } from './refresh/hot.mjs';
import { projectSources } from './project-graph.mjs';
import { scriptStyles } from './script-styles.mjs';
import { pngModules } from './graph-png.mjs';
import { hostBoundary } from './boundary.mjs';
import { Diagnostic, demand, projectRoot, host, documentHost, virtualList, localWebView } from './common.mjs';

const require = createRequire(import.meta.url);
const router = require.resolve('@spinon/router');
const platformModule = require.resolve('@spinon/platform');
const remotePng = require.resolve('@spinon/platform/png');
const touch = require.resolve('@spinon/platform/touch');
export const touchEntry = require.resolve('./web-touch.mjs');
const extension = require.resolve('@spinon/platform/native');
const rendererCore = createRequire(documentHost).resolve('@spinon/renderer');
const adapters = new Map([
  [runtime,'spinon/refresh/runtime.mjs'],
  [shared.react,'spinon/refresh/react.cjs'],
  [shared['react/jsx-runtime'],'spinon/refresh/jsx.cjs'],
  [localWebView,'spinon/local-web-view.mjs'],
  [virtualList,'spinon/virtual-list.mjs'],
  [documentHost,'spinon/document.mjs'],
  [extension,'spinon/native.mjs'],
  [remotePng,'spinon/png.mjs'],
  [touch,'spinon/touch.mjs'],
  [touchEntry,'spinon/web-touch.mjs'],
  [platformModule,'spinon/platform.mjs'],
  [router,'spinon/router.mjs'],
  ...['receiver','vue-router','tanstack','svelte'].map(key=>[
    join(router,'../'+key+'.mjs'),'spinon/router/'+key+'.mjs',
  ]),
  [rendererCore,'spinon/renderer.mjs'],
  [require.resolve('@spinon/vue'),'spinon/vue/document.mjs'],
  [require.resolve('@spinon/svelte'),'spinon/svelte/document.mjs'],
  [require.resolve('@spinon/svelte/renderer'),'spinon/svelte/renderer.mjs'],
]);
const packages = /^(react|react-dom|react-reconciler|scheduler)(\/[^.]+)?$/;
const html = '<!doctype html><html lang="ko"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>스피논</title><main id="app"></main><script src="./app.js"></script></html>\n';
export function appShell(directory, separateStyle=false) {
  const file = join(directory,'App.css');
  const stat = lstatSync(file,{throwIfNoEntry:false});
  let css = '';
  if (stat) {
    demand(stat.isFile() && stat.size <= 1048576,'PROJECT','App.css는 1 MiB 이하의 일반 파일이어야 합니다.');
    try { css = new TextDecoder('utf-8',{fatal:true}).decode(readFileSync(file)); }
    catch { throw new Diagnostic('PROJECT','App.css를 UTF-8로 읽을 수 없습니다.'); }
    demand(!/<\/style|\0/i.test(css),'PROJECT','App.css에 스타일 종료 태그나 NUL을 사용할 수 없습니다.');
  }
  const shell = '<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>' +
    (separateStyle ? '' : css) + '</style></head><body><main id="app"></main></body></html>';
  demand(Buffer.byteLength(shell)<=1048576,'PROJECT','앱 문서의 전체 크기는 1 MiB 이하여야 합니다.');
  return {shell,css};
}

export const nameFor = (file, base) => {
  // Vite 소스맵은 기본 출력 디렉터리에서 원본까지의 상대 경로를 준다.
  const adapter = adapters.get(resolve(base,file)) ?? adapters.get(resolve(base,'dist',file));
  if (adapter) return adapter;
  if (file === join(host,'../button-host.mjs')) return 'spinon/host';
  if (file === join(base,'.spinon-entry.jsx')) return 'spinon/entry.jsx';
  const name = file.replaceAll('\\','/');
  if (name.startsWith('\0rolldown/')) return name.slice(1);
  if (name.includes('/node_modules/')) return 'vendor/' + name.split('/node_modules/').at(-1);
  if (name.includes('spinon:')) return 'spinon/' + name.split('spinon:').at(-1);
  const local = isAbsolute(file) ? relative(base,file) : name;
  return local.replace(/^(\.\.\/)+/, '');
};

export function moduleNames(chunk,directory,bundler,sharedModules=[]) {
  // Rspack이 모은 절대 경로는 설치 위치에 따라 순서가 바뀐다. 보고서의 이름으로 정렬한다.
  const modules = [...sharedModules,...chunk.moduleIds.map(id=>nameFor(id,directory))];
  return bundler==='rspack' ? modules.sort() : modules;
}

// 같은 진입점을 웹에서는 React DOM, 모바일에서는 Rust 문서를 소유하는 호스트에 연결한다.
export function spinonPlugin(directory, mobile, renderer, part) {
  return {
    name:'spinon-react',
    enforce:'pre',
    resolveId(id, importer) {
      if (id === '@spinon/renderer' && importer === '\0spinon:host') return rendererCore;
      if (part?.key && Object.hasOwn(shared, id)) return shared[id];
      if (part?.host && id === 'spinon:refresh') return runtime;
      if (part?.aliases?.has(id)) return part.aliases.get(id);
      if (id === join(directory,'.spinon-entry.jsx')) return '\0spinon:entry.jsx';
      if (id === 'spinon:touch') return touchEntry;
      if (id === 'spinon:host') return '\0' + id;
      if (id === 'spinon:app') return join(directory,'App.jsx');
      if (id === '@spinon/react/local-web-view' && renderer === 'document') return localWebView;
      if (id === '@spinon/react/virtual-list' && renderer === 'document') return virtualList;
      if (id === '@spinon/platform/native') return extension;
      if (id === '@spinon/platform/png') return remotePng;
      if (id === '@spinon/platform/touch') return touch;
      if (id === '@spinon/platform') return platformModule;
      if (id === '@spinon/router') return router;
      if (id === 'react-reconciler/constants.js' || packages.test(id)) return require.resolve(id);
    },
    load(id) {
      if (id === '\0spinon:host') return readFileSync(renderer === 'document' ? documentHost : join(host,'../button-host.mjs'),'utf8');
      if (id !== '\0spinon:entry.jsx') return;
      const entry = "import App from 'spinon:app';\n";
      if (mobile && renderer === 'document') {
        const args = part?.inspect ? "globalThis.spinon, false, 'data-spinon-source'" : '';
        return entry + "import {createAppRoot} from 'spinon:host'; createAppRoot(" + args + ").render(<App />);";
      }
      return entry + (mobile
        ? "import {createButtonRoot} from 'spinon:host'; const root = createButtonRoot(); globalThis.example = {counter() { root.render(<App />); }};"
        : "import {createRoot} from 'react-dom/client'; createRoot(document.getElementById('app')).render(<App />);");
    },
  };
}

export async function compile(directory, platform, mode, bundler='vite', graph=false, renderer, part, webButtonTaps=part?.webButtonTaps) {
  return prepare(directory,platform,mode,bundler,graph,renderer,part,false,webButtonTaps);
}

// 호스트 프로그램이 번들러를 소유할 때도 동일한 모듈 경계와 출력 검사를 쓴다.
export function documentConfiguration(directory,platform,bundler,webButtonTaps='same-button') {
  return prepare(directory,platform,'production',bundler,true,'document',undefined,true,webButtonTaps);
}

async function prepare(directory,platform,mode,bundler,graph,renderer,part,external,webButtonTaps) {
  demand(!renderer || (renderer === 'document' && (!graph || mode==='production')),
    'USAGE','문서 그래프는 프로덕션 빌드에서만 사용할 수 있습니다.');
  // 번들러가 해석한 중첩 모듈과 경계 검사·소스맵의 루트를 일치시킨다.
  directory = projectRoot(directory);
  const {shell,css} = renderer ? appShell(directory,graph && platform!=='web') : {};
  const png=graph && platform!=='web' && renderer==='document' ? pngModules(directory) : undefined;
  const styles=graph && renderer ? scriptStyles(directory,css,png,platform==='web') : undefined;
  demand(['vite','rspack'].includes(bundler),'USAGE','번들러는 vite 또는 rspack입니다.');
  const mobile = platform !== 'web';
  const start = performance.now();
  const locations = part && !part.host ? new Map() : undefined;
  const sources=styles && projectSources(directory,nameFor);
  const boundary = hostBoundary(directory,platform,graph,locations,undefined,styles,sources);
  demand(!part || (!graph && mode === 'development' && renderer === 'document'),
    'USAGE','React 교체는 개발용 문서 앱에서만 사용합니다.');
  const checked = new Set();
  if (mode==='production' && renderer==='document') {
    const inspect = boundary.plugin.transform;
    boundary.plugin.transform = (code,id)=>{
      const result=inspect(code,id);
      if (!id.startsWith(directory+'/') || id.includes('/node_modules/') ||
          !/\.[jt]s$/.test(id) || !code.includes('import')) return result;
      // Rspack의 ESM 출력은 비활성 분기의 본문을 남길 수 있다.
      return leaf(code,relative(directory,id))?.hot.transform(id,true) ?? result;
    };
  }
  if (part?.key) {
    const inspect = boundary.plugin.transform;
    boundary.plugin.transform = (code,id) => {
      const result=inspect(code,id);
      if (part.sources.get(id)!==code) return result;
      checked.add(id);
      return part.hot?.get(id)?.transform(id) ?? result;
    };
  }
  const plugin = spinonPlugin(directory,mobile,renderer,part);
  // 모듈 진입점은 별도의 호스트 스크립트가 없어도 첫 렌더링을 시작한다.
  const virtual = '\0spinon:entry.jsx';
  const entry = part?.host ? bootstrap(mobile) : part?.key
    ? part.entry
    : plugin.load(virtual) + (graph && mobile && !renderer ? '\nglobalThis.example.counter();\n' : '');
  // 변경 모듈을 적용할 때는 최초 호스트의 등록을 유지한다.
  const entrySource = !mobile && renderer==='document' && !part?.key && webButtonTaps==='same-button'
    ? "import 'spinon:touch';\n"+entry : entry;
  let chunk;
  try {
    if (bundler==='rspack') {
      const {rspackBuild,rspackConfiguration} = await import('./rspack.mjs');
      const options={directory,mode,source:entrySource,boundary,nameFor,graph,renderer,part,png};
      if (external) {
        const {config,read}=rspackConfiguration(options);
        return {config,read:result=>finish(read(result))};
      }
      chunk = await rspackBuild(options);
    } else {
      const {build} = await import('vite');
      const config={
        root:directory, configFile:false, envFile:false, publicDir:false, logLevel:'silent', mode,
        plugins:[boundary.plugin,...(sources?[sources.vite]:[]),{...plugin,
          ...(styles && {moduleParsed:styles.viteModule,generateBundle:styles.capture,resolveId:(id,importer)=>
            styles.viteResolve(id,importer) ?? plugin.resolveId(id,importer)}),
          load:id=>id===virtual ? entrySource : png && /\.png(?:[?#]|$)/i.test(id) ?
            png.load(id) : styles?.viteLoad(id) ?? plugin.load(id)}],
        oxc:{jsx:{runtime:'automatic',...(mode==='production' ? {development:false} : {})}},
        define:{'process.env.NODE_ENV':JSON.stringify(mode)},
        build:{
          write:false, target:'es2022', minify:false, sourcemap:'hidden',
          lib:{entry:join(directory,'.spinon-entry.jsx'), name:'Spinon', formats:[graph ? 'es' : 'iife'], fileName:()=>'app.js'},
          rolldownOptions:{experimental:{attachDebugInfo:'none'},output:{...(graph ? {chunkFileNames:'chunk-[hash].js'} : {}),sourcemapPathTransform:source => nameFor(source,directory)}},
        },
      };
      function read(result) {
        const outputs = [result].flat().flatMap(group => group.output);
        const chunks = outputs.filter(c => c.type === 'chunk');
        if (graph) {
          demand(chunks.filter(c=>c.isEntry).length===1 && chunks.some(c=>c.isEntry && c.fileName==='app.js'),
            'BUILD','ESM 진입점을 하나만 지정하세요.');
          return {files:Object.fromEntries(outputs.map(c=>[c.fileName,c.type==='chunk' ? c.code : c.source])),
            moduleIds:chunks.flatMap(c=>c.moduleIds)};
        } else {
          const chunk = chunks[0];
          demand(chunks.length === 1 && chunk.isEntry && !chunk.imports.length && !chunk.dynamicImports.length &&
            !outputs.some(c => c.type === 'asset' && !c.fileName.endsWith('.map')) && chunk.map,
            'BUILD','단일 JS 번들과 소스맵만 허용합니다. 외부 모듈과 별도 에셋을 확인하세요.');
          return chunk;
        }
      }
      if (external) return {config,read:result=>finish(read(result))};
      chunk=read(await build(config));
    }
  } catch (e) {
    if (e instanceof Diagnostic) throw e;
    if (boundary.failure) throw boundary.failure;
    const missing=sources?.missing();
    if (missing) throw missing;
    const info = e.errors?.[0] ?? e;
    const location = info.loc || e.loc;
    const message = String(info.message || e.message).replace(/\x1b\[[0-9;]*m/g,'').replaceAll(directory + '/', '/');
    const match = message.match(/\[\s+([^\n]+?\.[cm]?[jt]sx?):(\d+):(\d+)\s+\]/) ??
      message.match(/([\w./-]+\.[cm]?[jt]sx?):(\d+):(\d+)/);
    const source = location?.file || match?.[1] || 'App.jsx';
    const candidates = [...boundary.syntax.keys()].filter(name => source === name || source.endsWith('/'+name));
    const syntax = candidates.length === 1 ? boundary.syntax.get(candidates[0]) : null;
    const file = candidates.length === 1 ? candidates[0] : nameFor(source,directory).split('/').at(-1);
    // Vite의 loc 열은 0부터, 메시지와 원본 구문 분석기가 보고한 열은 1부터 시작한다.
    throw new Diagnostic('BUILD','소스와 import 경로를 확인하세요.', {
      file, line:syntax?.line ?? location?.line ?? (match ? Number(match[2]) : null),
      column:syntax?.column ?? (Number.isInteger(location?.column) ? location.column + 1 : match ? Number(match[3]) : null),
      reason:message.split('\n').find(line=>line.trim())?.slice(0,160),
    });
  }
  return finish(chunk);

  function finish(chunk) {
    if (boundary.failure) throw boundary.failure;
    const modules = moduleNames(chunk,directory,bundler,part?.modules);
    demand((part?.host || modules.includes('App.jsx')) && modules.some(id => id.includes('react/cjs/react.'+mode+'.js')) &&
      modules.some(id => id.includes('react-dom/')) !== mobile &&
      modules.some(id => id.includes('react-reconciler/')) === mobile, 'BUILD','대상별 React 모듈 구성이 다릅니다.');
    if (graph) {
      const {result:style,styleImports,webCss,deferredStyles,featureEntries,styleIds,styleRequests}=styles?.read(chunk.owners) ?? {};
      const page=styleImports && !mobile ?
        shell.replace('<style>'+css+'</style>',()=>'<style>'+webCss+'</style>') : shell;
      return {files:chunk.files,bundler,platform,
        ...(sources && {projectSources:sources.read(chunk.owners,styleIds,png,styleRequests)}),
        ...(png ? {images:png.files,...style}:style?.font || style?.sheets ?
          {font:style.font,sheets:style.sheets,css:webCss,...(style.styleSources && {styleSources:style.styleSources})}:{}),
        ...(renderer ? {shell:page} : {}),...(styleImports && {styleImports}),
        ...(deferredStyles && {deferredStyles}),...(featureEntries && {featureEntries}),...boundary.result()};
    }
    if (part?.host) return {code:chunk.code, modules};
    if (part?.key && checked.size !== part.sources.size) return { refresh: null };
    let code = chunk.code;
    let map = chunk.map.toString();
    let refresh;
    if (part?.key) {
      // 새 프로세스에 필요한 초기화 코드는 유지하고 교체 시 같은 행 번호로 앱 부분만 전송한다.
      const prefix = part.hostCode + '\n;\n';
      const hot=Array.from(part.hot?.values()??[],module=>module.id);
      const begin=hot.length?'globalThis.__spinonRefresh.begin('+JSON.stringify(hot)+');\n':'';
      const lines = (prefix+begin).split('\n').length - 1;
      const original = JSON.parse(map);
      original.mappings = ';'.repeat(lines) + original.mappings;
      map = JSON.stringify(original);
      refresh = {key:part.key, patch:'\n'.repeat(lines-(begin?1:0)) + begin + code};
      code = prefix + begin + code;
    }
    const file = (name, data) => ({name,bytes:Buffer.byteLength(data), sha256:createHash('sha256').update(data).digest('hex')});
    const files = [file('app.js',code),file('app.js.map',map)];
    const page = shell ? shell.replace(/<\/body><\/html>$/,'<script src="./app.js"></script></body></html>') : html;
    if (!mobile) files.push(file('index.html',page));
    if (mobile && shell) files.push(file('shell.html',shell));
    return {code, map, locations, ...(refresh && { refresh }), html:page, shell, css, report:{schemaVersion:1, platform, mode, bundler, renderer, files, modules, ...boundary.result(),
      finishedAt:new Date().toISOString(),buildMs:Math.round(performance.now()-start)}};
  }
}

export function writeBundle(dir, bundle) {
  mkdirSync(dir);
  const put = (name,value) => writeFileSync(join(dir,name),value,{flag:'wx'});
  put('app.js',bundle.code);
  put('app.js.map',bundle.map);
  if (bundle.report.platform === 'web') put('index.html',bundle.html);
  else if (bundle.shell) put('shell.html',bundle.shell);
  put('report.json',JSON.stringify(bundle.report,null,2)+'\n');
}
