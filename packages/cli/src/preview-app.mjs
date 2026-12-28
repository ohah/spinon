import { randomBytes } from 'node:crypto';
import { once } from 'node:events';
import { mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync } from 'node:fs';
import { createServer,get } from 'node:http';
import { tmpdir } from 'node:os';
import { join,resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { isDeepStrictEqual } from 'node:util';
import { demand, Diagnostic, diagnostics, devices, projectInfo, select } from './common.mjs';
import { nativeBuild, preview } from './native.mjs';
import { decode,encode,hostRecord,maxPacket,openHost,profile } from './preview-format.mjs';

const empty={shell:'<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style></style></head><body><main id="app"></main></body></html>',code:'void 0;'};

function buildHost(target,out,emit) {
  demand(out,'USAGE','--out으로 새 호스트 폴더를 지정하세요.');
  const directory=resolve(out);
  try { mkdirSync(directory,{mode:0o700}); }
  catch { throw new Diagnostic('PROJECT','쓰기 가능한 새 호스트 경로를 지정하세요.'); }
  nativeBuild(target.platform,empty.code,directory,true,empty.shell);
  demand(isDeepStrictEqual(target,profile(target.platform)),'STALE','빌드 중 네이티브 입력이 변경됐습니다.');
  const pkg=JSON.parse(readFileSync(join(directory,'preview.json'),'utf8'));
  const host=hostRecord(directory,target,pkg);
  writeFileSync(join(directory,'host.json'),JSON.stringify(host)+'\n',{flag:'wx'});
  emit(host);
}

export function endpoint(url) {
  const match=typeof url==='string' && /^http:\/\/127\.0\.0\.1:([1-9]\d{0,4})(\/spinon\/[a-f0-9]{32})$/.exec(url);
  demand(match && Number(match[1])<=65535,'USAGE','preview-serve가 발급한 로컬 개발 URL이 필요합니다.');
  return {hostname:'127.0.0.1',port:Number(match[1]),path:match[2]};
}

export function listen(current) {
  const path='/spinon/'+randomBytes(16).toString('hex');
  const server=createServer((request,response)=>{
    const headers={'Cache-Control':'no-store','X-Content-Type-Options':'nosniff'};
    if (request.headers.host!=='127.0.0.1:'+server.address()?.port ||
        request.headers.origin!==undefined || request.method!=='GET' || request.url!==path ||
        request.headers['x-spinon-preview']!=='1') {
      response.writeHead(403,headers).end();
      return;
    }
    const {tag,bytes}=current();
    if (request.headers['if-none-match']==='"'+tag+'"') {
      response.writeHead(304,headers).end();
      return;
    }
    response.writeHead(200,{...headers,'Content-Type':'application/octet-stream',
      'Content-Length':bytes.length,'ETag':'"'+tag+'"'}).end(bytes);
  });
  return {server,path};
}

// 개발 URL에서만 읽고 리다이렉트·프록시·쿠키·절대 경로를 사용하지 않는다.
export async function download(address,target,previous,signal) {
  const headers={'X-Spinon-Preview':'1'};
  if (previous) headers['If-None-Match']='"'+previous.tag+'"';
  const timeout=AbortSignal.any([signal,AbortSignal.timeout(5000)]);
  try {
    const request=get({...address,agent:false,headers,signal:timeout});
    const [response]=await once(request,'response');
    // 응답을 읽는 도중 취소해도 요청 측 오류가 프로세스 밖으로 새지 않게 한다.
    request.on('error',error=>response.destroy(error));
    try {
      if (response.statusCode===304 && previous) return null;
      const length=Number(response.headers['content-length']);
      const tag=/^"([0-9a-f]{64})"$/.exec(response.headers.etag)?.[1];
      demand(response.statusCode===200 && response.headers['content-type']==='application/octet-stream' &&
        tag && Number.isInteger(length) && length>0 && length<=maxPacket,
        'STALE','개발 URL의 응답과 번들 크기를 확인하세요.');
      const chunks=[];
      let size=0;
      for await (const chunk of response) {
        size+=chunk.length;
        demand(size<=length,'STALE','개발 응답 길이가 맞지 않습니다.');
        chunks.push(chunk);
      }
      demand(size===length,'STALE','불완전한 개발 번들입니다.');
      return {...decode(target,previous?.generation??0,Buffer.concat(chunks),tag),tag};
    } finally { response.destroy(); }
  } catch (error) {
    if (signal.aborted) return null;
    if (error instanceof Diagnostic) throw error;
    throw new Diagnostic('STALE','개발 URL 연결이 끊겼습니다. 서버 상태를 확인하세요.');
  }
}

async function serve(target,options,signal,emit) {
  const read=()=>{
    const {directory,renderer,framework,origin,storageId,linkScheme,external,platformEvents,nativeModule,platformActions}=projectInfo(options.project);
    demand(renderer==='document' && !framework && !origin && !storageId && !linkScheme && !external && !platformEvents && !nativeModule && !platformActions,
      'PROJECT','기본 호스트의 React 문서 앱만 미리볼 수 있습니다.');
    return directory;
  };
  const directory=read();
  const {compile}=await import('./bundle.mjs');
  const {createServer}=await import('vite');
  const work=mkdtempSync(join(tmpdir(),'spinon-preview-'));
  let watcher,current,generation=0;
  const {server,path}=listen(()=>current);
  try {
    watcher=await createServer({root:directory,configFile:false,envFile:false,publicDir:false,
      cacheDir:join(work,'cache'),logLevel:'silent',server:{middlewareMode:true,hmr:false,ws:false},
      optimizeDeps:{noDiscovery:true,include:[]}});
    let changed=0;
    watcher.watcher.on('all',(event,file)=>{
      if (['change','add','unlink'].includes(event) && /(?:\.[cm]?[jt]sx?|\.png|\/App\.css|\/spinon\.json)$/i.test(file)) changed=Date.now();
    });
    async function update() {
      changed=0;
      try {
        demand(read()===directory && isDeepStrictEqual(target,profile(target.platform)),
          'STALE','네이티브 입력이 변경됐습니다. 호스트와 개발 서버를 다시 시작하세요.');
        const bundle=await compile(directory,target.platform,'development',options.bundler,false,'document');
        current=encode(target,++generation,bundle);
      } catch (error) {
        if (error.code==='STALE') throw error;
        current=encode(target,++generation,{issue:error.code==='PROJECT'?'PROJECT':'BUILD'});
      }
    }
    await update();
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    emit({url:'http://127.0.0.1:'+server.address().port+path,generation,target});
    while (!signal.aborted) {
      if (changed && Date.now()-changed>=150) await update();
      await sleep(120);
    }
  } finally {
    server.close();
    server.closeAllConnections();
    await watcher?.close();
    rmSync(work,{recursive:true,force:true});
  }
}

async function open(target,options,signal,emit) {
  demand(options.host && options.device,'USAGE','--host와 --device가 필요합니다.');
  const address=endpoint(options.url);
  const path=resolve(options.host);
  const pkg=openHost(path,target);
  const device=select(devices(target.platform),options.device);
  const app=preview(device,path,pkg);
  let current,last,failed,submitted,started;
  const runtime={report(line) {
    if (!failed && /^exception /.test(line)) {
      failed=true;
      app.diagnostic({code:'RUNTIME'});
      emit({event:'error',generation:current.generation,code:'RUNTIME'});
    }
  }};
  try {
    while (!signal.aborted) {
      const next=await download(address,target,current,signal);
      if (signal.aborted) break;
      if (next) {
        if (!current) app.install(next.issue?empty:next);
        else if (!next.issue) app.restart(next.code,next.shell);
        current=next;
        last=null;
        submitted=false;
        failed=!!next.issue;
        started=Date.now();
        if (failed) {
          app.diagnostic({code:next.issue});
          emit({event:'error',generation:next.generation,code:next.issue});
        } else emit({event:'loading',generation:next.generation,id:pkg.id});
      }
      if (!failed) {
        const frame=await app.refresh(last,signal,()=>{},runtime);
        if (frame) {
          last=frame;
          if (!submitted) emit({event:'submitted',generation:current.generation,id:pkg.id});
          submitted=true;
        }
        demand(submitted || failed || Date.now()-started<30000,'RUNTIME','첫 화면을 확인하지 못했습니다.');
      }
      await sleep(300);
    }
  } finally { app.stop(); }
}

export async function previewCommand(command,options,emit) {
  const target=profile(options.platform);
  if (command!=='preview') {
    const env=diagnostics(options.platform,{javascriptOnly:command==='preview-serve'});
    demand(env.ready,'TOOLCHAIN','개발 도구 설치를 확인하세요.',env);
  }
  if (command==='preview-host') return buildHost(target,options.out,emit);
  const ctrl=new AbortController();
  const stop=()=>ctrl.abort();
  process.once('SIGINT',stop);
  process.once('SIGTERM',stop);
  try {
    await (command==='preview-serve'?serve:open)(target,options,ctrl.signal,emit);
  } finally {
    process.off('SIGINT',stop);
    process.off('SIGTERM',stop);
  }
}
