// CLI 표준 출력 보관본은 개인 파일로만 읽고 연결 주소·번들·임의 콘솔 인자는 출력하지 않는다.
import { readFileSync } from 'node:fs';
import { once } from 'node:events';
import { SourceMap } from 'node:module';
import { setTimeout as sleep } from 'node:timers/promises';
import { strict as assert } from 'node:assert';
import { WebSocket } from 'ws';

const notices = readFileSync(0,'utf8').trim().split('\n').map(l=>JSON.parse(l).data);
const dev = notices.findLast(p=>p?.type === 'inspector')?.url;
assert.ok(/^devtools:\/\/devtools\/bundled\/js_app\.html\?ws=127\.0\.0\.1:\d+\/[a-f0-9]{48}$/.test(dev));
const socket = 'ws://' + dev.split('?ws=')[1];
const report = {platform:notices.findLast(p=>p?.type === 'submitted')?.platform};
assert.ok(['android','ios'].includes(report.platform));

async function connect(address) {
  const ws = new WebSocket(address);
  const todo = new Map(), events = [];
  ws.on('message',data=>{
    const msg = JSON.parse(data);
    if (msg.id) {
      todo.get(msg.id)?.(msg);
      todo.delete(msg.id);
    } else events.push(msg);
  });
  await once(ws,'open');
  let next = 0;
  async function send(method,params={}) {
    const id = ++next;
    const response = new Promise(resolve=>todo.set(id,resolve));
    ws.send(JSON.stringify({id,method,params}));
    const data = await response;
    assert.ok(!data.error && data.result && !data.result.exceptionDetails,method);
    return data.result;
  }
  return {send,events,close:()=>ws.terminate()};
}

async function waitFor(fn) {
  for (let i=0;i<150;i++) {
    const result = await fn();
    if (result) return result;
    await sleep(40);
  }
  throw Error('응답 대기 시간 초과');
}

async function direct() {
  const start = performance.now();
  const {send,events,close} = await connect(socket);
  try {
    await send('Runtime.enable');
    await send('Debugger.enable');
    const parsed = events.find(m=>m.method==='Debugger.scriptParsed' && m.params.url==='spinon:///app.js')?.params;
    const {scriptId,sourceMapURL} = parsed;
    report.mapMs = Math.round(performance.now()-start);
    assert.ok(sourceMapURL.startsWith('data:application/json;base64,'));
    const json = JSON.parse(Buffer.from(sourceMapURL.split(',')[1],'base64'));
    const map = new SourceMap(json);
    const src = json.sources.findIndex(s=>s.endsWith('App.jsx'));
    assert.ok(src>=0 && json.sourcesContent[src].split('\n')[2].includes('스피논 🚀'));
    const loc = map.findEntry.bind(map);
    let startLine = -1;
    for(let i=0;i<parsed.endLine;i++) {
      const entry = loc(i,1e6);
      if(entry.originalSource===json.sources[src] && entry.originalLine===2 && entry.generatedLine===i) {
        startLine=i;
        break;
      }
    }
    assert.ok(startLine>0);
    const {locations} = await send('Debugger.getPossibleBreakpoints',{
      start:{scriptId,lineNumber:startLine,columnNumber:0},
      end:{scriptId,lineNumber:startLine+1,columnNumber:0},
    });
    const {breakpointId} = await send('Debugger.setBreakpoint',{location:locations[0]});
    const count = events.length;
    const result = send('Runtime.evaluate',{expression:'spinonProbe(41)'});
    const pause = await waitFor(()=>events.slice(count).find(m=>m.method==='Debugger.paused'));
    assert.ok(pause.params.hitBreakpoints.includes(breakpointId));
    const [frame] = pause.params.callFrames;
    const {lineNumber,columnNumber} = frame.location;
    assert.equal(frame.functionName,'spinonProbe');
    const mapped = loc(lineNumber,columnNumber);
    assert.ok(mapped.originalSource===json.sources[src] && mapped.originalLine===2);
    const local = await send('Debugger.evaluateOnCallFrame',{callFrameId:frame.callFrameId,expression:'answer'});
    assert.equal(local.result.value,42);
    report.breakpoint = {name:frame.functionName,lineNumber,columnNumber,source:'App.jsx',line:mapped.originalLine+1,answer:local.result.value};
    await send('Debugger.removeBreakpoint',{breakpointId});
    await send('Debugger.resume');
    assert.equal((await result).result.value,42);
    const log = events.slice(count).find(m=>m.method==='Runtime.consoleAPICalled' && m.params.type==='log');
    assert.deepEqual(log.params.args.map(a=>a.value),['스피논 🚀',42]);
    report.console = ['스피논 🚀',42];
    await send('Profiler.enable');
    report.profiles = [];
    for(let i=0;i<4;i++) {
      await send('Profiler.start');
      await send('Runtime.evaluate',{expression:'spinonLoad()'});
      const {profile} = await send('Profiler.stop');
      assert.ok(profile.samples.length && profile.nodes.some(n=>n.callFrame.functionName==='spinonLoad'));
      report.profiles.push({samples:profile.samples.length,nodes:profile.nodes.length,spinonLoad:true});
    }
    const begin = events.length;
    void send('Runtime.evaluate',{expression:'debugger; globalThis.didResume="다시 🚀"'}).catch(()=>{});
    await waitFor(()=>events.slice(begin).find(m=>m.method==='Debugger.paused'));
  } finally { close(); }
  await sleep(550);
  const retry = await connect(socket);
  try {
    const after = await retry.send('Runtime.evaluate',{expression:'globalThis.didResume'});
    assert.equal(after.result.value,'다시 🚀');
    report.disconnect = after.result.value;
  } finally { retry.close(); }
}

// 별도 임시 프로필의 Chrome에 내장된 DevTools 안에서 실행한다.
async function inspectFrontend() {
  const sdk = await import('./core/sdk/sdk.js');
  const target = sdk.TargetManager.TargetManager.instance().primaryPageTarget();
  const dm = target.model(sdk.DebuggerModel.DebuggerModel);
  const debug = target.debuggerAgent(), runtime = target.runtimeAgent();
  async function until(fn) {
    for (let attempt=0;attempt<200;attempt++) {
      const found = fn();
      if (found) return found;
      await new Promise(resolve=>setTimeout(resolve,40));
    }
    throw Error('프런트엔드 응답 대기 초과');
  }
  const app = await until(()=>dm.scripts().find(s=>s.sourceURL==='spinon:///app.js'));
  const map = await until(()=>dm.sourceMapManager().sourceMapForClient(app));
  const path = map.sourceURLs().find(u=>u.endsWith('/App.jsx'));
  const pos = map.sourceLineMapping(path,2,0);
  const location = {scriptId:app.scriptId,lineNumber:pos.lineNumber,columnNumber:pos.columnNumber};
  const {breakpointId} = await debug.invoke_setBreakpoint({location});
  const answer = runtime.invoke_evaluate({expression:'spinonProbe(41)'});
  const frame = await until(()=>dm.isPaused() && dm.selectedCallFrame());
  const at = frame.location();
  const entry = map.findEntry(at.lineNumber,at.columnNumber);
  const local = await debug.invoke_evaluateOnCallFrame({callFrameId:frame.id,expression:'answer'});
  await debug.invoke_removeBreakpoint({breakpointId});
  await debug.invoke_resume({});
  const result = (await answer).result.value;
  const prof = target.profilerAgent();
  await prof.invoke_enable({});
  await prof.invoke_start({});
  await runtime.invoke_evaluate({expression:'spinonLoad()'});
  const {profile} = await prof.invoke_stop({});
  const ui = await import('./ui/legacy/legacy.js');
  await ui.ViewManager.ViewManager.instance().showView('console');
  const dom = await until(()=>document.body.innerText.includes('스피논 🚀 42'));
  return {fn:frame.functionName,source:entry.sourceURL.split('/').at(-1),line:entry.sourceLineNumber+1,
    local:local.result.value,result,console:dom,samples:profile.samples.length,
    spinonLoad:profile.nodes.some(n=>n.callFrame.functionName==='spinonLoad')};
}

async function chrome(port) {
  assert.ok(/^\d+$/.test(port));
  const origin = 'http://127.0.0.1:' + port;
  const list = async path=>(await fetch(origin+'/json/'+path,{redirect:'error'})).json();
  const info = await list('version');
  const browser = await connect(info.webSocketDebuggerUrl);
  let targetId, front;
  try {
    ({targetId} = await browser.send('Target.createTarget',{url:dev}));
    const tab = await waitFor(async()=>(await list('list')).find(t=>t.id===targetId && t.title==='DevTools'));
    front = await connect(tab.webSocketDebuggerUrl);
    await waitFor(async()=>(await front.send('Runtime.evaluate',{
      expression:'document.readyState==="complete" && document.body.innerText.includes("Spinon")',
    })).result.value);
    const {result} = await front.send('Runtime.evaluate',{
      expression:'('+inspectFrontend.toString()+')()',awaitPromise:true,returnByValue:true,
    });
    const {samples,...tested} = result.value;
    assert.deepEqual(tested,{fn:'spinonProbe',source:'App.jsx',line:3,local:42,result:42,console:true,spinonLoad:true});
    assert.ok(samples>0);
    report.chrome = info.Browser;
    report.frontend = result.value;
  } finally {
    front?.close();
    if (targetId) await browser.send('Target.closeTarget',{targetId});
    browser.close();
  }
}

const timer = setTimeout(()=>{ console.error('Inspector 검증 시간 초과');process.exit(1); },30000);
try {
  if (process.argv[2]) await chrome(process.argv[2]);
  else await direct();
  console.log(JSON.stringify(report));
} finally { clearTimeout(timer); }
