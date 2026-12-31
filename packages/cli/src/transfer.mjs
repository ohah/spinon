// 네트워크 응답은 임시 폴더의 검증기에만 전달한다. HTTP 완료와 검증 성공을 모두 기다린다.
import { spawn } from 'node:child_process';
import { lstat, mkdir, mkdtemp, rename, rm, rmdir } from 'node:fs/promises';
import { get as getHttp } from 'node:http';
import { get as getHttps } from 'node:https';
import { dirname, join, resolve } from 'node:path';
import { Transform } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import {openPublisher} from './publisher-tool.mjs';
import { demand, Diagnostic, toolOutputLimit } from './common.mjs';
import { checkExecution, failed, storageFull } from './publisher-report.mjs';
import { insufficientSpace, readReport, wireBudget } from './publisher.mjs';

const networkError = reason => new Diagnostic('PROJECT','OTA 전송을 완료하지 못했습니다.', {reason});

function response(url,signal) {
  const get = url.protocol === 'https:' ? getHttps : getHttp;
  return new Promise((resolve,reject)=>{
    const request = get(url,{agent:false,headers:{'accept-encoding':'identity'},signal},resolve);
    request.on('error',reject);
    request.on('upgrade',(_reply,socket)=>{
      socket.destroy();
      reject(networkError('HttpStatus'));
    });
  });
}

function checkCancellation(cancel) {
  if (cancel.aborted) throw networkError('Interrupted');
}

async function receive(binary,url,options,path,timeout,maxBytes,cancel) {
  const deadline = performance.now()+timeout;
  // 취소와 기한 만료 중 먼저 도착한 신호만 수신과 검증을 중단한다.
  const timer = AbortSignal.timeout(timeout);
  const signal = AbortSignal.any([cancel,timer]);
  const interruption = ()=>networkError(timer.aborted && signal.reason===timer.reason ? 'Timeout' : 'Interrupted');
  const reply = await response(url,signal).catch(error=>{
    if (signal.aborted) throw interruption();
    throw error;
  });
  if (reply.statusCode !== 200 || reply.headers['content-range'] !== undefined ||
      !['identity',undefined].includes(reply.headers['content-encoding'])) {
    reply.destroy();
    throw networkError('HttpStatus');
  }
  const declared = Number(reply.headers['content-length']);
  if (declared > maxBytes) {
    reply.destroy();
    // 서버의 선언은 실제로 받은 길이가 아니다. 정수로 정확히 표시할 수 있을 때만 싣는다.
    const details = {reason:'Size',source:'content-length',maxWireBytes:maxBytes};
    if (Number.isSafeInteger(declared)) details.declaredBytes = declared;
    throw new Diagnostic('PROJECT','서버가 알린 OTA 본문 크기가 전송량 한도를 넘습니다.',details);
  }
  if (signal.aborted || performance.now()>=deadline) {
    reply.destroy();
    throw signal.aborted ? interruption() : networkError('Timeout');
  }
  let child;
  try {
    child = spawn(binary,['unpack-stdin',String(timeout),resolve(options.config),resolve(options.base),path],
      {stdio:['pipe','pipe','ignore']});
  } catch (error) {
    reply.destroy();
    checkExecution(error.code ?? 'EXECUTION');
  }
  const closed = new Promise(resolve=>{
    let failure;
    child.on('error',error=>{ failure = error.code || 'EXECUTION'; });
    child.on('close',(code,signal)=>resolve(failure ?? (signal ? 'INTERRUPTED' : code)));
  });
  if (!child.pid) {
    reply.destroy();
    checkExecution(await closed);
    failed('Execution');
  }
  return verifyResponse(child,closed,reply,signal,deadline,maxBytes,interruption);
}

async function verifyResponse(child,closed,reply,signal,deadline,maxBytes,interruption) {
  // 한 요청에 전용으로 띄운 검증기다. 종료를 기다리는 사이에 최초 중단 사유를 바꾸지 않는다.
  let stopped;
  function stop(reason) {
    if (stopped) return;
    stopped = reason;
    reply.destroy();
    child.stdout.destroy();
    if (child.exitCode===null && child.signalCode===null) child.kill('SIGKILL');
  }
  const abort = ()=>stop(interruption());
  signal.addEventListener('abort',abort,{once:true});
  reply.once('error',()=>{
    // 검증기가 먼저 입력을 닫았다면 파이프가 응답도 닫는다. 이때는 도구 진단이 우선이다.
    if (!reply.complete && !signal.aborted && !child.stdin.destroyed) stop(networkError('Interrupted'));
  });
  // HTTP 본문과 별개로 검증기가 보낸 원본 바이트를 센다. UTF-8은 출력이 끝난 뒤 한 번만 푼다.
  const chunks = [];
  let reportBytes = 0;
  child.stdout.on('data',chunk=>{
    reportBytes += chunk.length;
    if (reportBytes <= toolOutputLimit) {
      chunks.push(chunk);
      return;
    }
    chunks.length = 0;
    stop('OutputLimit');
  });
  let count = 0;
  const limit = new Transform({
    transform(chunk,_encoding,next) {
      count += chunk.length;
      if (count > maxBytes) {
        // 이 조각은 검증기로 보내지 않는다. 아직 도착하지 않은 본문 길이는 알 수 없다.
        const error = new Diagnostic('PROJECT','OTA 본문을 받는 중 전송량 한도를 넘었습니다.',
          {reason:'Size',source:'body',maxWireBytes:maxBytes,observedBytes:count});
        stop(error);
        return next(error);
      }
      next(null,chunk);
    },
  });
  // 검증기가 실패해 입력을 일찍 닫은 경우에도 진단을 먼저 회수한다.
  const [error,status] = await Promise.all([
    pipeline(reply,limit,child.stdin,{signal}).then(()=>null,reason=>reason),closed,
  ]);
  signal.removeEventListener('abort',abort);
  if (stopped==='OutputLimit') failed('OutputLimit');
  if (stopped) throw stopped;
  checkExecution(status);
  const out = Buffer.concat(chunks,reportBytes);
  const ok = status === 0;
  const result = {ok,out,error:status};
  if (!ok && out.length) return readReport(result,'unpack-stdin');
  if (error || !reply.complete) throw networkError('Interrupted');
  const report = readReport(result,'unpack-stdin');
  // 큰 보고서를 동기로 검사하는 동안에는 시간 초과 이벤트가 실행될 수 없다.
  if (performance.now()>=deadline) throw networkError('Timeout');
  if (report.wireBytes !== count) throw networkError('Size');
  return report;
}

// 디스크에 쓰는 단계에서만 공간 부족을 판정한다. 네트워크나 검증기 오류와 구분한다.
function outputFailure(error){
  if (storageFull(error)) throw insufficientSpace();
  throw error;
}

export async function pullUrl(options,cancel=new AbortController().signal) {
  demand(['config','base','out','url'].every(key=>options[key]?.trim()),'USAGE',
    'pull-url에는 --config, --base, --url, --out 옵션이 필요합니다.');
  const maxBytes = wireBudget(options);
  const timeout = options['timeout-ms'] ?? '30000';
  demand(/^[1-9]\d{0,5}$/.test(timeout) && Number(timeout)<=300000,'USAGE','제한 시간은 1~300000밀리초입니다.');
  let url;
  try { url = new URL(options.url); } catch {}
  demand(url && !url.username && !url.password && !url.hash && (url.protocol === 'https:' ||
    (url.protocol === 'http:' && ['127.0.0.1','[::1]'].includes(url.hostname))),
    'USAGE','인증 정보와 조각이 없는 HTTPS 주소 또는 로컬 루프백 HTTP 주소를 지정하세요.');
  const out = resolve(options.out);
  let scratch,tool;
  try {
    // 끊어진 링크도 기존 경로다. 경합은 수신 뒤의 mkdir에서 다시 확인한다.
    const existing = await lstat(out).catch(error=>{
      if (error.code !== 'ENOENT') throw error;
    });
    if (existing) throw networkError('TransportOrStorage');
    checkCancellation(cancel);
    tool = openPublisher();
    scratch = await mkdtemp(join(dirname(out),'.spinon-download-')).catch(outputFailure);
    const path = join(scratch,'graph');
    checkCancellation(cancel);
    const report = await receive(tool.binary,url,options,path,Number(timeout),maxBytes,cancel);
    checkCancellation(cancel);
    // 대상이 이미 있으면 빈 디렉터리라도 교체하지 않는다.
    await mkdir(out,{mode:0o700}).catch(outputFailure);
    try {
      // 이동을 요청한 뒤에는 정상 설치 원본을 취소 처리로 지우지 않는다.
      checkCancellation(cancel);
      await rename(path,out).catch(outputFailure);
    } catch (error) {
      await rmdir(out).catch(()=>{});
      throw error;
    }
    return report;
  } catch (error) {
    if (error instanceof Diagnostic) throw error;
    throw networkError('TransportOrStorage');
  } finally {
    try { if (scratch) await rm(scratch,{force:true,recursive:true}); }
    finally { tool?.close(); }
  }
}

// 이 명령만 종료 신호를 보류한다. 이미 확인한 첫 신호를 정리 뒤 부모에 그대로 전달한다.
export async function pullUrlCommand(options,emit) {
  const controller = new AbortController();
  const signals = ['SIGINT','SIGTERM','SIGHUP'];
  let stopped;
  function stop(signal) {
    if (stopped) return;
    stopped = signal;
    controller.abort();
  }
  for (const signal of signals) process.on(signal,stop);
  try {
    const report = await pullUrl(options,controller.signal);
    if (!stopped) emit(report);
  } catch (error) {
    if (!stopped) throw error;
  } finally {
    for (const signal of signals) process.off(signal,stop);
    if (stopped) process.kill(process.pid,stopped);
  }
}
