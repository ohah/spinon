// --chrome일 때만 실제 CLI로 웹 앱을 빌드하고 전용 Chrome에서 실행한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {setTimeout as wait} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';

const live=process.argv.includes('--chrome');
const bin=process.env.AGENT_BROWSER_BIN||'agent-browser';
const chrome=(...args)=>execFileSync(bin,args,{encoding:'utf8',timeout:30000});
const sessions=()=>JSON.parse(chrome('session','list','--json')).data.sessions;
const saved=JSON.parse(readFileSync(new URL(
  '../../../spec/internal/evidence/j16-browser-apis-2026-12-28/observations.json',import.meta.url)));

function recorder(mode,other){
  return `#!${process.execPath}
const {execFileSync}=require('node:child_process');
const {appendFileSync,existsSync,readFileSync,unlinkSync,writeFileSync}=require('node:fs');
const args=process.argv.slice(2), [flag,name,action]=args;
const live=${live},mode=${JSON.stringify(mode)},other=${JSON.stringify(other)};
const log=row=>appendFileSync('log',JSON.stringify(row)+'\\n');
const run=()=>execFileSync(${JSON.stringify(bin)},args,{encoding:'utf8',timeout:30000,env:{...process.env,PATH:${JSON.stringify(process.env.PATH)}}});
if(flag==='session'){
  if(args.join(' ')!=='session list --json')process.exit(2);
  const sessions=live?JSON.parse(run()).data.sessions:other.slice();
  if(!live&&existsSync('owned'))sessions.push(readFileSync('owned','utf8'));
  log(['list',sessions]);
  console.log(JSON.stringify({success:true,data:{sessions}}));
  process.exit(0);
}
if(flag!=='--session'||other.includes(name)||!/^(state|spinon-test|spinon-surface|spinon-host|spinon-external|spinon-picker)-([a-f0-9-]+|sync_[0-9a-f]+)$/.test(name))process.exit(3);
if(action==='open'){
  if(existsSync('owned')||new URL(args[3]).hostname!=='127.0.0.1')process.exit(4);
  writeFileSync('owned',name);
}else if(readFileSync('owned','utf8')!==name)process.exit(5);
log(action==='tab'?[action,name,...args.slice(3)]:[action,name]);
let output=live?run():'';
if(action===mode&&!existsSync('ready')){
  writeFileSync('ready',name);
  for(let n=0;n<1500&&!existsSync('release');n++)Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,10);
  if(!existsSync('release'))process.exit(6);
}
if(action==='close')unlinkSync('owned');
if(!live&&name.startsWith('spinon-external-')&&action!=='close'){
  const {allowed}=JSON.parse(readFileSync('out/web-build.json'));
  const link=new URL(allowed);
  if(link.protocol!=='http:'||link.hostname!=='127.0.0.1'||link.pathname!=='/open/web')process.exit(7);
  if(action==='snapshot')output='link "내부 이동" 앱 안에서 이동 외부 화면 42';
  if(action==='click'&&args[3]==='a[href="'+allowed+'"]'){
    require('node:http').get(link,res=>{if(res.statusCode!==200)process.exitCode=8;res.resume();});
  }
  if(action==='get')output=allowed;
}
log(['done',action,name]);
if(mode==='double'&&(action==='snapshot'||action==='close'||(action==='eval'&&name.startsWith('spinon-picker-'))))throw Error(action+' failed');
if(mode==='open-error'&&action==='open')throw Error('opening failed');
if(!live&&action==='eval')output=args[3]==='isSecureContext'?'true':JSON.stringify(${JSON.stringify(saved.web)});
process.stdout.write(output);`;
}

async function exercise(t,entry,mode,signal,bundler='vite'){
  const cwd=mkdtempSync(join(tmpdir(),'spinon-local-web-'));
  const file=name=>join(cwd,name);
  const has=name=>existsSync(file(name));
  const read=name=>readFileSync(file(name),'utf8');
  const rows=()=>has('log')?read('log').trim().split('\n').map(line=>JSON.parse(line)):[];
  const other=live?sessions():['default','state-existing'];
  const api=entry==='apis',external=entry==='external';
  if(api){
    const module=new URL('../scripts/browser-api-reference.mjs',import.meta.url).href;
    writeFileSync(file('run.mjs'),`import {apis,webTypes} from '${module}';
      import {writeFileSync} from 'node:fs';
      writeFileSync('types',JSON.stringify({apis,web:await webTypes()}));`);
  }else{
    mkdirSync(file('src'));
    mkdirSync(file('scripts'));
    copyFileSync(new URL('../scripts/check-'+entry+'.mjs',import.meta.url),file('scripts/run.mjs'));
    writeFileSync(file('run.mjs'),"import './scripts/run.mjs';");
    for(const name of ['examples','scripts/record-host.mjs','src/common.mjs','src/graph-files.mjs','scripts/browser-session.mjs','scripts/integrated-project.mjs','scripts/external-input.jsx','scripts/picker-input.jsx']){
      const source=fileURLToPath(new URL('../'+name,import.meta.url));
      if(existsSync(source))symlinkSync(source,file(name));
    }
    // 웹 결과까지만 관찰한다. 모바일 경계에서는 빌드나 장치 호출을 시작하지 않는다.
    writeFileSync(file('src/main.mjs'),`import {writeFileSync} from 'node:fs';
      if(process.argv[process.argv.indexOf('--platform')+1]!=='web'){
        writeFileSync('mobile','');process.exit(70);
      }
      if(${live})await import(${JSON.stringify(new URL('../src/main.mjs',import.meta.url).href)});
      else {
        if(${entry==='picker'}){
          const dir=process.argv[process.argv.indexOf('--out')+1];
          const {mkdirSync}=await import('node:fs');
          mkdirSync(dir);
          for(const name of ['index.html','app.js'])writeFileSync(dir+'/'+name,'');
        }
        console.log(JSON.stringify({data:{files:[],bundler:'vite'}}));
      }`);
  }
  if(external){
    mkdirSync(file('platform-tools'));
    writeFileSync(file('platform-tools/adb'),`#!${process.execPath}
      const {appendFileSync}=require('node:fs');
      const args=process.argv.slice(2);
      appendFileSync('log',JSON.stringify(['bridge',...args])+'\\n');
      if(args.includes('--no-rebind')&&${mode==='occupied'})process.exit(73);`,{mode:0o700});
  }
  writeFileSync(file('agent-browser'),recorder(mode,other),{mode:0o700});
  const child=spawn(process.execPath,['run.mjs','out','emulator-5574','11111111-1111-1111-1111-111111111111','unused',bundler,...(entry==='integrated'?['react']:[])],{
    cwd,env:{...process.env,...(external?{ANDROID_SDK_ROOT:cwd}:{}),PATH:cwd+':'+process.env.PATH,AGENT_BROWSER_BIN:file('agent-browser'),SPINON_SIM_DEVICE_SET:cwd}});
  const done=once(child,'exit');
  let stderr='';
  child.stderr.on('data',data=>stderr+=data);
  const alive=()=>child.exitCode===null&&child.signalCode===null;
  t.after(async()=>{
    if(!has('release'))writeFileSync(file('release'),'');
    if(alive())child.kill('SIGTERM');
    await done;
    if(live){
      for(const [a,id] of rows())if(a==='open'&&!other.includes(id)&&sessions().includes(id)){
        chrome('--session',id,'close');
        assert.ok(!sessions().includes(id));
      }
    }
    rmSync(cwd,{force:true,recursive:true});
  });
  if(signal){
    for(let n=0;n<1200&&alive()&&!has('ready');n++)await wait(25);
    assert.ok(has('ready'),stderr);
    assert.ok(child.kill(signal));
    await wait(100);
    writeFileSync(file('release'),'');
  }
  const [code,reason]=await done;
  const log=rows(), names=log.filter(([a])=>a==='open').map(row=>row[1]);
  const remaining=live?names.filter(name=>sessions().includes(name)):has('owned')?[read('owned')]:[];
  const actions=log.filter(([a])=>!['list','done','bridge'].includes(a));
  const bridge=log.filter(([a])=>a==='bridge');
  console.log(JSON.stringify({entry,mode,code,reason,...(actions.some(([a])=>a==='tab')?{tabs:actions.filter(([a])=>a==='tab').map(row=>row.slice(2))}:{}),...(external?{bundler,redirects:bridge.map(row=>row[4])}:entry==='picker'?{bundler}:{}),actions:actions.map(row=>row[0]),remaining:remaining.length,reachedMobileBoundary:has('mobile')}));
  assert.equal(names.length,1,stderr);
  assert.deepEqual(remaining,[]);
  const [name]=names;
  assert.ok(actions.every(row=>row[1]===name));
  assert.equal(actions.filter(row=>row[0]==='close').length,1);
  assert.equal(actions.at(-1)[0],'close');
  const end=log.findIndex(([a,b])=>a==='done'&&b==='close');
  assert.ok(end>0&&log.slice(end+1).some(([a,list])=>a==='list'&&!list.includes(name)));
  if(external){
    const normal=mode==='normal'||mode==='occupied';
    if(normal){
      const {allowed,bundler:built}=JSON.parse(read('out/web-build.json'));
      assert.equal(built,bundler);
      const {tree,url,arrived,received}=JSON.parse(read('out/web-result.json'));
      assert.ok(tree.includes('앱 안에서 이동')&&arrived.includes('외부 화면 42'));
      assert.equal(url,allowed);
      assert.match(url,/^http:\/\/127\.0\.0\.1:\d+\/open\/web\?item=42#one$/);
      assert.deepEqual(received,[{url:'/open/web?item=42',method:'GET'}]);
      const link=new URL(allowed);
      console.log(JSON.stringify({entry,bundler,destination:link.pathname+link.search+link.hash,received}));
      const spec='tcp:'+link.port;
      const prefix=['bridge','-s','emulator-5574','reverse'];
      assert.deepEqual(bridge,[[...prefix,'--no-rebind',spec,spec],
        ...(mode==='occupied'?[]:[[...prefix,'--remove',spec]])]);
      assert.ok(log.findIndex(([a])=>a==='bridge')>log.findLastIndex(([a])=>a==='list'));
      assert.equal(has('mobile'),mode==='normal');
      assert.equal(code,1);
      if(mode==='occupied')assert.match(stderr,/status: 73/);
      else assert.match(stderr,/status: 70/);
    }else{
      assert.deepEqual(bridge,[]);
      assert.ok(!has('out/web-result.json')&&!has('mobile'));
    }
  }
  if(signal){
    assert.deepEqual([code,reason],[null,signal],stderr);
    const i=log.findIndex(([a,b])=>a==='done'&&b===mode);
    assert.ok(i>0&&log[i+1][0]==='close');
    assert.ok(!has('types')&&!has('mobile'));
    assert.equal(has('out/web-build.json'),external||mode==='upload');
    if(mode==='upload'){
      assert.ok(has('out/web-cancel.png'));
      assert.ok(!has('out/web-big.json')&&!has('out/web-sample.json'));
      assert.equal(actions.filter(([a])=>a==='upload').length,1);
    }
  }else if(mode==='double'){
    assert.notEqual(code,0);
    assert.match(stderr,entry==='picker'?/eval failed/:/snapshot failed/);
    assert.match(stderr,/close failed/);
  }else if(mode==='open-error'){
    assert.notEqual(code,0);
    assert.match(stderr,/opening failed/);
    assert.ok(!has('mobile'));
  }else if(external){
    assert.ok(['normal','occupied'].includes(mode));
  }else if(entry==='picker'){
    assert.equal(code,1,stderr);
    assert.ok(has('mobile'),stderr);
    assert.equal(JSON.parse(read('out/web-build.json')).bundler,bundler);
    for(const [step,text] of Object.entries({initial:'대기',synthetic:'1 unavailable',cancel:'2 cancelled',big:'3 too-large',sample:'4 selected 262144'})){
      const rows=JSON.parse(read('out/web-'+step+'.json'));
      assert.ok(rows.some(r=>r.label===text));
      assert.equal(rows.find(r=>r.type==='file').value,'');
      assert.ok(has('out/web-'+step+'.png'));
    }
    assert.equal(actions.filter(([a])=>a==='upload').length,2);
    assert.equal(actions.filter(([a])=>a==='screenshot').length,5);
  }else if(api){
    assert.equal(code,0,stderr);
    assert.deepEqual(JSON.parse(read('types')),{apis:saved.apis,web:saved.web});
  }else{
    assert.ok(has('out/web-build.json')&&has('mobile'),stderr);
    assert.equal(code,1);
    assert.equal(actions.filter(row=>row[0]==='screenshot').length,entry==='integrated'?4:2);
    if(entry==='platform'||entry==='integrated'){
      assert.deepEqual(actions.filter(([action])=>action==='tab').map(row=>row.slice(2)),
        [['new','about:blank'],['close']]);
    }
  }
}
for(const [mode,signal] of [['open','SIGTERM'],['get','SIGINT']]){
  test('external '+mode+' 중단 때 포트를 예약하지 않고 전용 세션을 닫는다',
    t=>exercise(t,'external',mode,signal));
}
for(const bundler of ['vite','rspack']){
  test('external '+bundler+' 웹 종료를 확인한 뒤 모바일 경계에서 예약을 해제한다',
    t=>exercise(t,'external','normal',undefined,bundler));
}
if(!live)for(const mode of ['occupied','double','open-error']){
  test('external '+mode+' 예약 및 수집 오류를 보존한다',t=>exercise(t,'external',mode));
}
if(live)test('picker 파일 전송 응답을 기다릴 때 중단해도 세션을 닫는다',
  t=>exercise(t,'picker','upload','SIGHUP'));
else test('picker 관찰과 종료 오류를 함께 보고한다',t=>exercise(t,'picker','double'));
if(live)for(const bundler of ['vite','rspack']){
  test('picker '+bundler+' 두 파일을 선택하고 종료한 뒤 모바일 검사로 간다',
    t=>exercise(t,'picker','normal',undefined,bundler));
}
for(const entry of ['incoming','platform','integrated','apis','picker']){
  for(const [mode,signal] of [['open','SIGTERM'],['eval','SIGINT']]){
    test(entry+' '+mode+' 중단 뒤 전용 세션 종료',t=>exercise(t,entry,mode,signal));
  }
  if((live&&entry!=='picker')||entry==='apis')test(entry+' 정상 관찰 뒤 전용 세션 종료',t=>exercise(t,entry,'normal'));
  if(!live)test(entry+' 열기 오류 뒤 전용 세션 종료',t=>exercise(t,entry,'open-error'));
}
