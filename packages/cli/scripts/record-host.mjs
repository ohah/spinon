// 전용 브라우저 세션, AVD, Simulator의 실제 화면과 입력만 사용한다.
import assert from 'node:assert/strict';
import { promisify } from 'node:util';
import { execFile, execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { writeFileSync } from 'node:fs';
import { setTimeout as sleep } from 'node:timers/promises';
import { adb, devices, select, simctl } from '../src/common.mjs';
import { preview } from '../src/native.mjs';

function run(bin,args,input,encoding='utf8') {
  const {PATH,HOME,USER,TMPDIR} = process.env;
  return execFileSync(bin,args,{input,encoding,env:{PATH,HOME,USER,TMPDIR},
    maxBuffer:16*1024*1024,timeout:30000,stdio:['pipe','pipe','pipe']});
}

// 수집기는 여러 문서를 열 수 있다. 진행 중인 명령이 끝나기 전에 닫으면 뒤늦게 Chrome이 남는다.
const activeBrowsers = new Set();
const signals = ['SIGINT','SIGTERM','SIGHUP'];
let stopping;

function releaseBrowsers() {
  for (const session of [...activeBrowsers]) {
    try { session.close(); }
    catch (error) {
      console.error(error);
      if (!process.exitCode) process.exitCode=1;
    }
  }
}

function interrupted(signal) {
  stopping ??= signal;
  if ([...activeBrowsers].some(session=>session.busy)) return;
  releaseBrowsers();
  // 정리한 뒤 원래 종료 신호를 호출자에게 돌려준다.
  const original=stopping;
  stopping=undefined;
  if (!process.listenerCount(original)) process.kill(process.pid,original);
}

function track(session) {
  if (!activeBrowsers.size) {
    process.on('exit',releaseBrowsers);
    for (const signal of signals) process.on(signal,interrupted);
  }
  activeBrowsers.add(session);
}

function forget(session) {
  if (activeBrowsers.delete(session) && !activeBrowsers.size) {
    process.off('exit',releaseBrowsers);
    for (const signal of signals) process.off(signal,interrupted);
  }
}

export async function browser(load) {
  const html = load('index.html'), code = load('app.js');
  const server = createServer((req,res)=>{
    if (req.url==='/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(code);
    else if (req.url==='/') res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'}).end(html);
    else res.writeHead(404).end();
  });
  const name = 'spinon-record-'+randomUUID();
  const bin = process.env.AGENT_BROWSER_BIN||'agent-browser';
  const command = (...args)=>run(bin,['--session',name,...args]);
  const listed = ()=>{
    let reply;
    try { reply=JSON.parse(run(bin,['session','list','--json'])); }
    catch (cause) { throw new Error('브라우저 세션 목록을 읽지 못했습니다',{cause}); }
    const sessions=reply?.data?.sessions;
    assert.ok(reply?.success===true && Array.isArray(sessions) &&
      sessions.every(id=>typeof id==='string'),'브라우저 세션 목록을 읽지 못했습니다');
    return sessions.includes(name);
  };
  function closeOwnedSession() {
    const pause=new Int32Array(new SharedArrayBuffer(4));
    let failure;
    for(let attempt=0;attempt<2;attempt++){
      try { command('close'); }
      catch (error) { failure??=error; }
      // 종료 응답과 목록 갱신 사이에는 지연이 있다. 전용 이름이 남았을 때만 한 번 더 요청한다.
      const deadline=performance.now()+3000;
      for(;;){
        if(!listed()){
          if(failure)throw failure;
          return;
        }
        if(performance.now()>=deadline)break;
        Atomics.wait(pause,0,0,100);
      }
    }
    throw failure??new Error('종료를 요청한 브라우저 세션이 남아 있습니다. '+name);
  }
  let started=false,closed=false,closeRequested=false;
  const session={
    busy:false,
    close() {
      if (closed) return;
      closed=true;
      server.close();
      server.closeAllConnections();
      if (!activeBrowsers.has(session)) return;
      try { closeOwnedSession(); }
      finally { forget(session); }
    },
  };
  const agent=(...args)=>{
    assert.ok(!closed && !stopping && !session.busy && activeBrowsers.has(session),'열린 브라우저가 없습니다');
    return command(...args);
  };
  // 서버의 요청을 처리하는 동안에도 종료 신호를 받는다. 명령이 끝나면 같은 이름을 닫는다.
  async function request(...args) {
    assert.ok(!closed && !stopping && !session.busy && activeBrowsers.has(session),'열린 브라우저가 없습니다');
    const {PATH,HOME,USER,TMPDIR} = process.env;
    session.busy=true;
    try {
      const {stdout}=await promisify(execFile)(bin,['--session',name,...args],
        {env:{PATH,HOME,USER,TMPDIR},timeout:30000});
      return stdout;
    } finally {
      session.busy=false;
      if (stopping) interrupted(stopping);
      else if (closeRequested) session.close();
    }
  }
  const evaluate = js => JSON.parse(agent('eval',js));
  return {
    evaluate,
    action(command,...args) {
      assert.ok(['back','click','eval','find','get','press','screenshot','set','snapshot','wait'].includes(command));
      return request(command,...args);
    },
    async start() {
      assert.ok(!started && !closed && !stopping);
      started=true;
      server.listen(0,'127.0.0.1');
      await once(server,'listening');
      assert.ok(!closed && !stopping && !listed(),'사용 중인 브라우저 세션입니다');
      track(session);
      await request('open','http://127.0.0.1:'+server.address().port+'/');
      return evaluate('({scale:devicePixelRatio,version:navigator.userAgent,locale:navigator.language,viewport:[innerWidth,innerHeight],dark:matchMedia("(prefers-color-scheme: dark)").matches})');
    },
    observe() {
      return evaluate(`Array.from(document.querySelectorAll('#app *'),el=>{
        const {x,y,width,height}=el.getBoundingClientRect();
        return {tag:el.localName,parent:el.parentElement.localName,
          label:el.getAttribute('aria-label')||el.alt||el.textContent,
          value:el.value,enabled:!el.disabled,frame:{x,y,width,height},
          image:el.naturalWidth};
      })`);
    },
    capture(file) {
      agent('screenshot',file);
      writeFileSync(file+'.txt',agent('snapshot'));
    },
    async type() { agent('fill','input','73'); },
    insert(text) { agent('keyboard','inserttext',text); },
    press(key) { agent('press',key); },
    tap(x,y) {
      agent('mouse','move',x,y);
      agent('mouse','down');
      agent('mouse','up');
    },
    close() {
      if (session.busy) closeRequested=true;
      else session.close();
    },
  };
}

// 화면 트리에서 이 실행이 설치한 앱의 노드만 남긴다.
const extract = `
import json,re,sys,xml.etree.ElementTree as ET
text=sys.stdin.read()
root=ET.fromstring(text[:text.index('</hierarchy>')+len('</hierarchy>')])
items=[]
for n in root.iter('node'):
    if n.get('package')!=sys.argv[1]: continue
    left,top,right,bottom=map(int,re.findall(r'-?[0-9]+',n.get('bounds')))
    items.append(dict(role=n.get('class'),label=n.get('content-desc') or n.get('text'),value=n.get('text'),
        enabled=n.get('enabled')=='true',frame=dict(x=left,y=top,width=right-left,height=bottom-top)))
    if len(sys.argv)>2: items[-1]['focused']=n.get('focused')=='true'
print(json.dumps(items))
`;

export function mobile(platform,dir,pkg,id,socket) {
  assert.ok(id);
  const target = select(devices(platform),id);
  const ios = platform==='ios';
  assert.equal(pkg.dev,false);
  assert.equal(pkg.app,ios ? 'Spinon.app' : 'Spinon.apk');
  const app = preview(target,dir,pkg);

  const host = mobileInput(platform,pkg.id,id,socket);
  const {android} = host;
  return {
    start() {
      let info;
      if (ios) {
        const device = host.device;
        const {width_points,height_points,density} = device.screen_dimensions;
        const locale = run('xcrun',[...simctl,'spawn',id,'defaults','read','NSGlobalDomain','AppleLocale']).trim();
        const dark = run('xcrun',[...simctl,'ui',id,'appearance']).trim()==='dark';
        info = {version:device.os_version,model:device.name,scale:density,viewport:[width_points,height_points],locale,dark};
      } else {
        const density = android('wm','density').match(/\d+/g).at(-1);
        const size = android('wm','size').match(/\d+x\d+/g).at(-1);
        const scale = Number(density)/160;
        info = {version:android('getprop','ro.build.version.release'),sdk:android('getprop','ro.build.version.sdk'),
          nightMode:android('cmd','uimode','night'),
          locale:android('getprop','persist.sys.locale') || android('getprop','ro.product.locale'),
          scale,viewport:size.split('x').map(n=>Number(n)/scale)};
      }
      app.install();
      return {...info,app:pkg.id};
    },
    ...host,
    close() { app.stop(); },
  };
}

// 개발 세션은 CLI에서 설치·종료하므로 해당 기기의 관찰과 입력만 공유한다.
export function mobileInput(platform,appId,id,socket) {
  const ios = platform==='ios';
  const apple = (...args)=>run(process.env.IDB||'idb',['--companion',socket,...args]);
  const android = (...args)=>run(adb,['-s',id,'shell',...args]).trim();
  function tap(x,y) {
    if (ios) apple('ui','tap',x,y);
    else android('input','tap',x,y);
  }
  let device;
  if (ios) {
    assert.ok(socket);
    device = JSON.parse(apple('describe','--json'));
    assert.equal(device.udid,id);
    assert.equal(device.target_type,'simulator');
  }
  return {
    device,android,
    swipe(up) {
      if (ios) {
        const [start,end] = up ? ['620','300'] : ['230','720'];
        apple('ui','swipe','292',start,'292',end,'--duration','0.68','--delta','20');
      } else {
        const [start,end] = up ? ['1700','850'] : ['620','1990'];
        android('input','swipe','800',start,'800',end,'680');
      }
    },
    observe(title='출석 기록',{focus=false}={}) {
      if (ios) {
        const rows = JSON.parse(apple('ui','describe-all'));
        if (!rows.some(x=>x.role==='AXApplication' && x.AXLabel==='스피논') ||
            !rows.some(x=>title instanceof RegExp?title.test(x.AXLabel):x.AXLabel===title)) return [];
        const summary = ({AXLabel:label,AXValue:value,enabled,role,frame})=>({label,value,enabled,role,frame});
        return rows.filter(x=>['AXApplication','AXImage','AXStaticText','AXButton','AXLink','AXTextField','AXGroup'].includes(x.role))
          .map(row=>{
            const item = summary(row);
            if (row.role==='AXGroup' && row.role_description==='list') {
              // 이 예제는 한 행만 갖는다. 전체 조회와 좌표 조회는 따로 보존한다.
              item.roleDescription = row.role_description;
              const {x,y,width,height} = row.frame;
              const point = [String(Math.round(x+width/2)),String(Math.round(y+height/2))];
              item.rowAtCenter = summary(JSON.parse(apple('ui','describe-point',...point,'--nested')));
            }
            return item;
          });
      }
      return JSON.parse(run('python3',['-I','-S','-c',extract,appId,...(focus?['focus']:[])],
        run(adb,['-s',id,'exec-out','uiautomator','dump','/dev/tty'])));
    },
    capture(file) {
      if (ios) run('xcrun',[...simctl,'io',id,'screenshot',file]);
      else writeFileSync(file,run(adb,['-s',id,'exec-out','screencap','-p'],undefined,'buffer'));
    },
    async type(x,y) {
      tap(x,y);
      await sleep(450);
      if (ios) apple('ui','text','73');
      else {
        android('input','text','73');
        await sleep(350);
        if (android('dumpsys','input_method').includes('mInputShown=true')) android('input','keyevent','4');
      }
    },
    tap,
  };
}
