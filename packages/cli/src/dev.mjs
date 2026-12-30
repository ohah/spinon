import { createServer as httpServer } from 'node:http';
import { randomBytes } from 'node:crypto';
import { once } from 'node:events';
import { mkdtempSync, rmSync } from 'node:fs';
import { join, extname } from 'node:path';
import { tmpdir } from 'node:os';
import { setTimeout as sleep } from 'node:timers/promises';
import { Diagnostic, demand } from './common.mjs';
import { developmentChunks,chunkPage,serveChunk } from './dev-chunks.mjs';
import { devCompiler } from './refresh.mjs';
import { watchProject } from './watch-project.mjs';
import { compileFramework } from './frameworks.mjs';
import { compile } from './bundle.mjs';
import { nativeBuild, preview, issueFile } from './native.mjs';
import { observeBuild, observeRuntime, runtimeReporter } from './runtime.mjs';
import { publish } from './session.mjs';
import keywords from './inspect-keywords.json' with {type:'json'};
import { treeReceiver, observeDocument, pickDocument } from './web-tree.mjs';

function recordRefresh(session, result) {
  const reset = result === 'fallback' || result === 'reset';
  session.record('refresh-' + result, reset ? {
    message: result === 'fallback'
      ? '모듈 교체를 확인할 수 없어 전체 리로드합니다. 입력과 React 상태가 초기화됩니다.'
      : '현재 변경은 전체 리로드가 필요합니다. 입력과 React 상태가 초기화됩니다.',
  } : {});
}

async function webPreview(session, bundle, port, reporter, pick) {
  const token = randomBytes(16).toString('hex');
  const receive = treeReceiver(session,reporter);
  let current = bundle;
  let base = session.generation;
  let refreshed = 0;
  let fault = null;
  let origin;
  const server = httpServer((req,res) => {
    const send = (body, type='text/plain', status=200) => {
      res.writeHead(status,{'Content-Type':type+'; charset=utf-8','Cache-Control':'no-store','X-Content-Type-Options':'nosniff'});
      res.end(body);
    };
    if (!origin || 'http://'+req.headers.host !== origin) return send('',undefined,403);
    if (req.method === 'POST' && req.headers.origin === origin && current.report.renderer === 'document' &&
        req.url === '/tree/'+token+'/'+session.generation) return receive(req,send);
    if (req.method === 'POST' && req.headers.origin === origin &&
        req.url === '/frame/'+token+'/'+session.generation) {
      reporter().report(req.headers['x-spinon-diagnostic']);
      if (reporter().failed || current.report.renderer === 'document') return send('');
      const value = req.headers['x-spinon-number'];
      if (typeof value === 'string' && /^(0|[1-9]\d{0,2})$/.test(value)) {
        session.frame({node:1,role:'button',value:Number(value),source:'dom'});
      }
      return send('');
    }
    if (req.method === 'POST' && req.headers.origin === origin && refreshed &&
        req.url === '/refresh/'+token+'/'+session.generation) {
      const result = req.headers['x-spinon-refresh'];
      if (result === 'accepted' || result === 'fallback') recordRefresh(session,result);
      return send('');
    }
    if (req.method !== 'GET') return send('',undefined,405);
    if (req.url === '/status/'+token) {
      const issue=fault ?? reporter().failure;
      const error=issue && {...issue,file:issueFile(issue.code,issue.file)};
      return send(JSON.stringify({generation:session.generation,error}),'application/json');
    }
    if (req.url === '/style/'+token) {
      if (typeof current.css !== 'string') return send('',undefined,404);
      return send(JSON.stringify({base,generation:session.generation,css:current.css,...(refreshed && {refreshed})}),'application/json');
    }
    if (req.url === '/version') return send(String(session.generation));
    if (req.url === '/app.js?refresh='+session.generation && current.refresh && refreshed) {
      return send(current.refresh.patch+'\n//# sourceMappingURL=app.js.map','text/javascript');
    }
    if (current.chunks && (req.url.startsWith('/chunks/') || req.url==='/app.js' || req.url==='/app.js.map')) {
      return serveChunk(req,send,current,session.generation);
    }
    if (req.url === '/app.js') return send(current.code+'\n//# sourceMappingURL=app.js.map','text/javascript');
    if (req.url === '/app.js.map') return send(current.map,'application/json');
    // 브라우저에서 내부 경로를 새로고침할 때도 같은 앱 진입점을 사용한다.
    if (req.url !== '/' && !(req.headers['sec-fetch-mode']==='navigate' &&
        req.headers.accept?.includes('text/html'))) return send('',undefined,404);
    // 문서의 입력값과 버튼 텍스트를 숫자 카운터 진단으로 보내지 않는다.
    const observeCount = current.report.renderer === 'document'
      ? `
      const identity = {ids:new WeakMap(),serial:0};
      ${pick ? '(' + pickDocument.toString() + ')(identity);' : ''}
      const observe = () => (${observeDocument.toString()})('/tree/${token}/' + generation,identity,${JSON.stringify(keywords)});
      let watching = observe();
      changeStyle = async next => {
        const response = await fetch('/style/${token}');
        if (!response.ok) return false;
        const update = await response.json();
        const style = document.querySelector('head > style');
        if (!style || update.generation !== next || update.base > generation || typeof update.css !== 'string') return false;
        const stop = await watching;
        stop?.();
        const replace = update.refreshed > generation;
        generation = next;
        if (replace) {
          const hot = globalThis.__spinonRefresh;
          const version = hot?.version;
          refresh.pending = true;
          refresh.failed = false;
          const accepted = hot && await new Promise(resolve => {
            const script = document.createElement('script');
            const done = ok => { clearTimeout(timeout); script.remove(); resolve(ok); };
            const timeout = setTimeout(() => done(false), 3500);
            script.src = '/app.js?refresh=' + next;
            script.onload = () => done(!refresh.failed && hot.version === version + 1);
            script.onerror = () => done(false);
            document.head.appendChild(script);
          });
          refresh.pending = false;
          fetch('/refresh/${token}/' + next,{method:'POST',keepalive:true,
            headers:{'X-Spinon-Refresh':accepted ? 'accepted' : 'fallback'}}).catch(()=>{});
          if (!accepted) return false;
        }
        if (style.textContent !== update.css) style.textContent = update.css;
        watching = observe();
        return true;
      };` : `
      const observer = new MutationObserver(() => {
        const button = document.querySelector('#app button');
        if (button) fetch('/frame/${token}/' + generation, {method:'POST',headers:{'X-Spinon-Number':button.textContent}}).catch(()=>{});
      });
      observer.observe(document.getElementById('app'), {childList:true,subtree:true,characterData:true});
`;
    const client = `<script>
      let generation = ${session.generation};
      let changeStyle;
      const refresh = {pending:false, failed:false};
      (${observeRuntime.toString()})(() => '/frame/${token}/' + generation, refresh, ${JSON.stringify(current.modules)});
      ${observeCount}
      (${observeBuild.toString()})('/status/${token}', generation, changeStyle);
    </script>`;
    // CSS 주석이나 문자열 속의 같은 글자를 바꾸지 않는다.
    if (current.chunks) return send(chunkPage(current,session.generation,client),'text/html');
    const start = current.html.lastIndexOf('<script src="./app.js"></script>');
    if (start < 0) return send('',undefined,500);
    send(current.html.slice(0,start)+client+current.html.slice(start).replace('./app.js','/app.js'),'text/html');
  });
  server.listen(port,'127.0.0.1');
  try { await once(server,'listening'); }
  catch { throw new Diagnostic('DEVICE','웹 개발 서버 포트를 사용할 수 없습니다. --port를 변경하세요.'); }
  origin = 'http://127.0.0.1:' + server.address().port;
  return {
    url:origin+'/',
    style() { return true; },
    async update() { return true; },
    restart(next, preserve, refresh) {
      if (!preserve) {
        base = session.generation+1;
        refreshed = 0;
      } else if (refresh) refreshed = session.generation+1;
      current = next;
      fault = null;
    },
    diagnostic(error) {
      const {file,line,column} = error.details;
      fault = {code:error.code,file,line,column};
    },
    stop() { server.close(); server.closeAllConnections(); },
  };
}

export async function dev(directory, device, options, emit) {
  const mobile = device.platform !== 'web';
  const ctrl = new AbortController();
  const stop = () => ctrl.abort();
  process.once('SIGINT',stop);
  process.once('SIGTERM',stop);
  const work = mkdtempSync(join(tmpdir(),'spinon-dev-'));
  let vite, session, app, inspector, announced = false;
  try {
    let changed = 0;
    vite = await watchProject(directory,work,file=>{
      const documentAsset = options.renderer === 'document' &&
        (file === join(directory,'App.css') || (options.chunks && file===join(directory,'spinon.json')) || extname(file).toLowerCase() === '.png' ||
         (options.chunks && ['.ttf','.css'].includes(extname(file).toLowerCase())));
      const component = options.framework && extname(file) === '.'+options.framework;
      return documentAsset || component || /^\.[cm]?[jt]sx?$/.test(extname(file));
    },()=>{changed = Date.now();});
    const compileApp = options.framework
      ? () => compileFramework(directory,device.platform,'development',options.framework,options.bundler,options.webButtonTaps)
      : devCompiler(compile,directory,device.platform,options.bundler,options.renderer,options.webButtonTaps);
    const build = async () => {
      if (options.chunks) return developmentChunks(directory,device.platform,options.bundler,options.storageId,options.webButtonTaps);
      const bundle=await compileApp();
      if (options.inspector) {
        const {debugScript} = await import('./inspector.mjs');
        bundle.code = debugScript(bundle);
      }
      if (!mobile && options.storageId) (await import('./settings.mjs')).addSettings(bundle,options.storageId);
      return bundle;
    };
    const initial = await build();
    const pkg = mobile ? nativeBuild(device.platform,initial.code,work,true,initial.shell,options.pick,options.networkOrigin,initial.target,options.storageId,options.linkScheme,options.external,undefined,options.platformEvents,options.nativeModule,options.platformActions,options.inspector) : null;
    if (ctrl.signal.aborted) return;
    session = publish(device,pkg?.id || 'web',emit,directory,options.pick);
    session.build(initial.report,initial.locations,initial.css);
    let runtime = runtimeReporter(session,initial);
    if (mobile) {
      if (options.inspector) {
        const {inspectorServer} = await import('./inspector.mjs');
        inspector = await inspectorServer(device,pkg.id);
      }
      app = preview(device,work,pkg,inspector?.path);
      app.install();
    } else app = await webPreview(session,initial,Number(options.port || 0),()=>runtime,options.pick);
    session.record('ready',app.url ? {url:app.url} : {});
    // 실행 코드가 같아도 원본 코드의 위치가 달라지면 새 소스맵으로 교체한다.
    const identity = bundle => JSON.stringify([bundle.report.featureEntries,bundle.report.files.map(f=>[f.name,f.sha256])]);
    let last, previous = identity(initial), active = initial;
    let failure = false;
    let pendingSince = Date.now();
    while (!ctrl.signal.aborted) {
      if (changed && Date.now()-changed >= 130) {
        changed = 0;
        try {
          const next = await build();
          const hash = identity(next);
          if (previous !== hash || failure || runtime.failed) {
            const styleOnly = typeof next.css === 'string' && !runtime.failed &&
              next.code === active.code && next.map === active.map;
            const refresh = !inspector && !styleOnly && !runtime.failed && !!next.refresh &&
              next.refresh.key === active.refresh?.key && next.css === active.css;
            if (styleOnly || refresh) session.invalidate();
            const preserve = styleOnly ? await app.style(next.css,ctrl.signal)
              : refresh && await app.update(next.refresh.patch,ctrl.signal);
            if (ctrl.signal.aborted) break;
            if (!mobile) app.restart(next,preserve,refresh);
            else if (!preserve) {
              inspector?.reset();
              announced = false;
              app.restart(next.code,next.shell,next.target);
            }
            if (mobile && preserve && failure) app.diagnostic(null);
            const reset = !preserve && !!active.refresh;
            active = next;
            session.build(next.report,next.locations,next.css);
            if (refresh) recordRefresh(session, !mobile ? 'available' : preserve ? 'accepted' : 'fallback');
            else if (reset && !styleOnly) recordRefresh(session, 'reset');
            if (styleOnly) session.record(!mobile ? 'style-available' : preserve ? 'style-update' : 'style-fallback');
            runtime = runtimeReporter(session,next);
            previous = hash;
            pendingSince = Date.now();
            failure = false;
            last = undefined;
          }
        } catch (e) {
          const invalidStyle = options.renderer === 'document' && e instanceof Diagnostic && e.code === 'PROJECT';
          if (!(e instanceof Diagnostic) || (e.code !== 'BUILD' && !invalidStyle)) throw e;
          failure = true;
          app.diagnostic(e);
          session.record('build-error',{code:e.code,api:e.details.api,kind:e.details.kind,file:e.details.file,line:e.details.line,column:e.details.column});
          emit({type:'diagnostic',code:e.code,message:e.message,...e.details});
        }
      }
      if (mobile && !runtime.failed) {
        const frame = await app.refresh(last,ctrl.signal,session.invalidate,runtime);
        if (runtime.failed) {
          app.diagnostic(runtime.failure);
          continue;
        }
        if (frame?.source === 'gpu-submit') {
          const first = last?.pid !== frame.pid;
          last = frame;
          if (first) {
            session.record('submitted',{source:frame.source});
            if (inspector && !announced) {
              demand(app.inspectorReady(),'DEVICE','앱 디버거 연결 경로를 열지 못했습니다.');
              emit({...inspector.ready(),platform:device.platform,id:device.id,app:pkg.id,generation:session.generation});
              announced = true;
            }
          }
          if (frame.nodes) session.document(frame);
        } else if (frame) {
          last = frame;
          const u = Math.floor(Math.min(frame.width,frame.height)/100);
          session.frame({...frame,role:'button',source:'os-capture',
            bounds:[Math.floor(frame.width/2)-38*u,Math.floor(frame.height/2)-20*u,76*u,40*u]});
        }
        demand(last || Date.now()-pendingSince < 30000,'RUNTIME','첫 화면이 확인되지 않았습니다. 기기와 앱 실행 상태를 확인하세요.');
      }
      await sleep(mobile ? 230 : 100);
    }
  } finally {
    try {
      try { inspector?.close(); }
      finally { app?.stop(); }
    }
    finally {
      session?.close();
      await vite?.close();
      rmSync(work,{recursive:true,force:true});
      process.off('SIGINT',stop);
      process.off('SIGTERM',stop);
    }
  }
}
