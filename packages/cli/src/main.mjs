#!/usr/bin/env node
import { readFileSync, mkdirSync, writeFileSync, existsSync, lstatSync } from 'node:fs';
import { parseArgs } from 'node:util';
import { join, resolve } from 'node:path';
import { Diagnostic, demand, diagnostics, devices, select, project, projectInfo, version, exits } from './common.mjs';
import { query } from './session.mjs';

const args = process.argv.slice(2);
const commands = {
  bindings:['project','out','modules'],
  'check-css':['platform','profile','file'],
  create:['renderer','framework'], doctor:['platform'], devices:['platform'], build:['project','platform','out','bundler','renderer','chunks','bindings'],
  graph:['project','platform','out','app-id','runtime-id','bundler','embed','ota-preview','max-wire-bytes','max-staging-bytes'],
  'preview-host':['platform','out'], 'preview-serve':['platform','project','bundler'],
  preview:['platform','host','url','device'],
  'pack-local':['config','base','graph','out','max-wire-bytes','dry-run'], 'pull-url':['config','base','url','out','timeout-ms','max-wire-bytes'],
  'gc-local':['store','targets','apply'],
  'publish-local':['store','config','base','graph','max-wire-bytes'], 'pull-local':['store','config','base','out'],
  analyze:['project','platform','out','bundler','renderer'],
  dev:['project','platform','device','port','bundler','renderer','pick','chunks','inspector'], sessions:['platform','device','project'],
  logs:['project','platform','device','session','limit'], inspect:['project','platform','device','session','revision','styles'],
  profile:['project','platform','device','session'], version:[], help:[],
};
const cmd = args[0] === '--version' ? 'version' : args[0] === '--help' || !args.length ? 'help' : args[0];
const command = Object.hasOwn(commands,cmd) ? cmd : 'unknown';
const json = args.includes('--json');
const help = 'spinon create <새 경로> [--renderer document] [--framework vue|svelte] | check-css --file <파일> --platform web|android|ios [--profile <이름>] | bindings --project <경로> --out <새 경로> [--modules] | doctor | devices | build --out <새 경로> [--renderer document] [--chunks] [--bindings <모듈 폴더>] | preview-host --platform android|ios --out <새 경로> | preview-serve --project <경로> --platform android|ios | preview --host <폴더> --platform android|ios --url <개발 URL> --device <ID> | graph --platform android|ios --app-id <ID> --runtime-id <ID> --out <새 경로> [--embed [--ota-preview <대상설정> [--max-wire-bytes <바이트>] [--max-staging-bytes <바이트>]]] | publish-local --store <경로> --config <파일> --base <경로> --graph <경로> [--max-wire-bytes <바이트>] | pull-local --store <경로> --config <파일> --base <경로> --out <새 경로> | gc-local --store <경로> --targets <설정 목록> [--apply] | pack-local --config <파일> --base <경로> --graph <경로> (--out <새 파일> | --dry-run) [--max-wire-bytes <바이트>] | pull-url --config <파일> --base <경로> --url <주소> --out <새 경로> [--timeout-ms <밀리초>] [--max-wire-bytes <바이트>] | analyze --out <새 경로> | dev [--pick] [--inspector | --chunks] | sessions | logs | inspect tree | inspect node <ID> [--styles] | inspect selected [--styles] | profile | version\n--project <경로> --platform web|android|ios --bundler vite|rspack --device <ID> --session <ID> --json';

function emit(data, error) {
  const packet = {schemaVersion:1,version,command,ok:!error,...(error ? {error} : {data})};
  const stream = error && !json ? process.stderr : process.stdout;
  const content = json ? JSON.stringify(packet) : data?.help || data?.url || JSON.stringify(error || data,null,2);
  stream.write(content+'\n');
}

async function main() {
  demand(command !== 'unknown','USAGE',help);
  let parsed;
  try {
    const options = {json:{type:'boolean'}};
    for (const key of commands[command]) options[key] = {type:['pick','apply','embed','chunks','inspector','modules','styles','dry-run'].includes(key) ? 'boolean' : 'string'};
    parsed = parseArgs({args:args.slice(1),options,allowPositionals:true,tokens:true});
    const names = parsed.tokens.filter(t=>t.kind === 'option').map(t=>t.name);
    demand(new Set(names).size === names.length && Object.values(parsed.values).every(Boolean),'USAGE',help);
  } catch { throw new Diagnostic('USAGE',help); }
  const {values:o,positionals:pos} = parsed;
  const platform = o.platform || 'web';
  demand(['web','android','ios'].includes(platform),'USAGE','플랫폼은 web, android 또는 ios입니다.');
  if (o.renderer) demand(o.renderer === 'document','USAGE','문서 앱에는 --renderer document를 사용하세요.');
  if (o.bundler) demand(['vite','rspack'].includes(o.bundler),'USAGE','번들러는 vite 또는 rspack입니다.');
  if (command === 'create') {
    demand(pos.length === 1 && pos[0],'USAGE','create 다음에 새 프로젝트 경로를 지정하세요.');
    if (o.framework) demand(['vue','svelte'].includes(o.framework),'USAGE','--framework는 vue 또는 svelte입니다.');
    const dir = resolve(pos[0]);
    try { mkdirSync(dir); } catch { throw new Diagnostic('PROJECT','쓰기 가능한 상위 폴더 아래에 새 경로를 지정하세요.'); }
    try {
      if (o.framework) {
        const entry = 'App.'+o.framework;
        for (const [name,file] of [[entry,'../examples/record/'+entry],['App.css','../examples/record/App.css'],
          ['icon.png','../../../assets/spinon-icon-192.png']]) {
          writeFileSync(join(dir,name),readFileSync(new URL(file,import.meta.url)),{flag:'wx'});
        }
        const meta = {schemaVersion:1,framework:o.framework,renderer:'document',entry};
        writeFileSync(join(dir,'spinon.json'),JSON.stringify(meta)+'\n',{flag:'wx'});
        return emit({created:true,...meta});
      }
      if (o.renderer) {
        for (const file of ['App.jsx','App.css','spinon.json']) {
          const data = readFileSync(new URL('../examples/document/'+file, import.meta.url));
          writeFileSync(join(dir,file),data,{flag:'wx'});
        }
        return emit({created:true,entry:'App.jsx',renderer:o.renderer});
      }
      writeFileSync(join(dir,'spinon.json'),'{"schemaVersion":1,"entry":"App.jsx"}\n',{flag:'wx'});
      writeFileSync(join(dir,'App.jsx'),`import { useState } from 'react';

export default function App() {
  const [value, update] = useState(0);
  return <button onClick={() => update(n => n + 1)}>{value}</button>;
}
`,{flag:'wx'});
    } catch { throw new Diagnostic('PROJECT','예제를 쓰지 못했습니다. 파일 권한을 확인하세요.'); }
    return emit({created:true,entry:'App.jsx'});
  }
  if (command === 'inspect') {
    demand((['tree','selected'].includes(pos[0]) && pos.length===1) ||
      (pos[0] === 'node' && pos.length===2 && /^[1-9]\d*$/.test(pos[1])),'USAGE','inspect tree, inspect selected 또는 inspect node <ID>를 사용하세요.');
    o.node = pos[1];
    o.selected = pos[0] === 'selected';
    demand(!o.styles || o.node || o.selected,'USAGE','--styles는 inspect node 또는 inspect selected에서만 사용하세요.');
  } else demand(!pos.length,'USAGE',help);
  if (command === 'help') return emit({help});
  if (command === 'version') return emit({version});
  if (command === 'check-css') {
    const {checkCss} = await import('./check-css.mjs');
    return emit(checkCss(o));
  }
  if (['preview-host','preview-serve','preview'].includes(command)) {
    const {previewCommand} = await import('./preview-app.mjs');
    return previewCommand(command,o,emit);
  }
  if (command === 'pull-url') {
    const {pullUrlCommand} = await import('./transfer.mjs');
    return pullUrlCommand(o,emit);
  }
  if (['publish-local','pull-local','pack-local','gc-local'].includes(command)) {
    const {localRelease} = await import('./publisher.mjs');
    return emit(localRelease(command,o));
  }
  if (command === 'devices') return emit({devices: (o.platform ? [platform] : ['web','android','ios']).flatMap(devices)});
  if (command === 'doctor') {
    const results = (o.platform ? [platform] : ['web','android','ios']).map(diagnostics);
    demand(results.every(x=>x.ready),'TOOLCHAIN','누락된 도구를 확인하세요.',{results});
    return emit({results});
  }
  if (['sessions','inspect','profile','logs'].includes(command)) {
    if (o.project) o.project = project(o.project);
    return emit(query(command,o));
  }

  const analyze = command === 'analyze';
  const graph = command === 'graph';
  if (graph) {
    for (const key of ['max-wire-bytes','max-staging-bytes']) {
      demand(!o[key] || (o.embed && o['ota-preview']),'USAGE',
        'graph의 --'+key+'에는 --embed와 --ota-preview가 필요합니다.');
    }
    demand(platform !== 'web' && [o['app-id'],o['runtime-id']].every(v=>v && v.trim()===v &&
      v.isWellFormed() && Buffer.byteLength(v)<=4096 && !/\p{Cc}/u.test(v)),
      'USAGE','graph는 android 또는 ios와 유효한 --app-id, --runtime-id가 필요합니다.');
  }
  if (command === 'build' || analyze || graph) demand(o.out,'USAGE','--out으로 새 디렉터리를 지정하세요.');
  if (o.port) demand(platform === 'web' && /^\d+$/.test(o.port) && Number(o.port)<=65535,'USAGE','웹 포트 범위는 0~65535입니다.');
  const info=projectInfo(o.project);
  const {directory:dir,renderer,framework,origin,storageId,linkScheme,external,platformEvents,nativeModule,platformActions} = info;
  if (o.bindings) {
    const {verifyModuleBindings}=await import('./module-contract.mjs');
    verifyModuleBindings(resolve(o.bindings),info);
  }
  if (command==='bindings') {
    demand(o.out,'USAGE','바인딩을 생성할 새 폴더를 지정하세요.');
    if (o.modules) {
      const {generateModuleBindings}=await import('./module-contract.mjs');
      return emit(generateModuleBindings(resolve(o.out),info));
    }
    const {generateBindings}=await import('./native-module.mjs');
    return emit(generateBindings(resolve(o.out),nativeModule));
  }
  if (nativeModule) o.nativeModule=nativeModule;
  if (origin) o.networkOrigin = origin;
  if (linkScheme) o.linkScheme = linkScheme;
  if (external) o.external = external;
  if (platformActions) o.platformActions=platformActions;
  if (platformEvents) o.platformEvents = true;
  if (storageId) o.storageId = storageId;
  if (o.chunks) demand(!framework && !o.pick && (command==='dev' || platform==='web') && (o.renderer ?? renderer)==='document',
    'USAGE','--chunks는 React 문서 앱의 웹 build와 세 대상의 dev에서 사용합니다. --pick과 함께 쓸 수 없습니다.');
  if (framework) {
    demand((command==='build' || command==='dev' || analyze) && !o.pick,
      'USAGE','Vue와 Svelte는 build, analyze와 dev를 지원합니다. --pick은 사용할 수 없습니다.');
    o.framework = framework;
  }
  if (command === 'dev') o.renderer ??= renderer;
  if (platform==='web' && (o.renderer ?? renderer)==='document')
    o.webButtonTaps = info.webButtonTaps ?? 'same-button';
  demand(!o.inspector || (o.renderer === 'document' && platform !== 'web' && !o.chunks),
    'USAGE','--inspector는 모바일 단일 문서 번들의 dev에서 사용하세요.');
  demand(!o.pick || o.renderer === 'document','USAGE','--pick은 문서 앱 개발에서만 사용할 수 있습니다.');
  if (graph) demand(Boolean(o.embed)===(renderer==='document'),'USAGE',
    'React 문서 앱의 graph에는 --embed가 필요하며 카운터에는 사용할 수 없습니다.');
  let ota;
  if (o['ota-preview']) {
    demand(o.embed && !origin && !storageId && !linkScheme && !external && !platformEvents && !nativeModule && !platformActions,'USAGE',
      '--ota-preview는 추가 호스트 권한이 없는 내장 문서 앱에서 사용하세요.');
    const {readPolicy} = await import('./ota-preview.mjs');
    ota = readPolicy(o['ota-preview'],platform,o['app-id'],o['runtime-id'],o);
  }
  const env = diagnostics(platform, { javascriptOnly: analyze || (graph && !o.embed) });
  demand(env.ready,'TOOLCHAIN','도구 설치를 확인하세요.',env);
  if (command === 'dev') {
    const device = select(devices(platform),o.device);
    const {dev} = await import('./dev.mjs');
    return dev(dir,device,o,emit);
  }
  const out = resolve(o.out);
  demand(!existsSync(out) && !lstatSync(out,{throwIfNoEntry:false}),'PROJECT','기존 경로를 덮어쓰지 않습니다.');
  if (o.chunks) {
    const {buildWebChunks} = await import('./graph.mjs');
    return emit(await buildWebChunks(dir,out,o.bundler,storageId,o.webButtonTaps));
  }
  if (graph) {
    const {buildGraph} = await import('./graph.mjs');
    return emit(await buildGraph(dir,out,platform,o.bundler,o['app-id'],o['runtime-id'],o.embed ? {origin,storageId,linkScheme,external,ota,platformEvents,nativeModule,platformActions} : undefined));
  }
  const {compile,writeBundle} = await import('./bundle.mjs');
  const start = performance.now();
  const mode = analyze ? 'development' : 'production';
  const bundle = framework
    ? await (await import('./frameworks.mjs')).compileFramework(dir,platform,mode,framework,o.bundler,o.webButtonTaps)
    : await compile(dir,platform,mode,o.bundler,false,o.renderer ?? renderer,undefined,o.webButtonTaps);
  if (platform==='web' && storageId) (await import('./settings.mjs')).addSettings(bundle,storageId);
  const built = performance.now();
  try { writeBundle(out,bundle); }
  catch { throw new Diagnostic('PROJECT','빌드 파일을 쓸 수 없습니다. 새 경로와 권한을 확인하세요.'); }
  if (analyze) {
    const written = performance.now();
    const {saveAnalysis} = await import('./analysis.mjs');
    let report;
    try { report = saveAnalysis(out,bundle,built-start,written-built); }
    catch (error) {
      if (error instanceof TypeError) throw new Diagnostic('BUILD',error.message);
      throw new Diagnostic('PROJECT','분석 보고서를 쓸 수 없습니다.');
    }
    return emit(report);
  }
  let native;
  if (platform !== 'web') {
    const {nativeBuild} = await import('./native.mjs');
    native = nativeBuild(platform,bundle.code,out,false,bundle.shell,false,origin,undefined,storageId,linkScheme,external,undefined,platformEvents,nativeModule,platformActions);
  }
  const {files,buildMs,bundler,execution,diagnostics:issues} = bundle.report;
  emit({platform,files,buildMs,native,bundler,execution,diagnostics:issues,...(framework ? {framework} : {})});
}

main().catch(error => {
  const {code,message,details} = error instanceof Diagnostic ? error :
    new Diagnostic('INTERNAL','개발 도구가 예기치 않게 중단됐습니다. 설치와 권한을 확인하세요.');
  process.exitCode = exits[code];
  emit(null,{code,message,details});
});
