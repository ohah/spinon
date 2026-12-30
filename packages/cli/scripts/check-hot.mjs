import assert from 'node:assert/strict';
import { execFileSync,spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { cpSync,mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { mobileInput } from './record-host.mjs';

const [output,android,ios,socket,bundler='vite',mode='hot']=process.argv.slice(2);
assert.ok(['hot','chunks'].includes(mode));
const chunks=mode==='chunks';
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
assert.ok(output && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
const root=resolve(output);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const {PATH,HOME,USER,TMPDIR}=process.env;
const options={env:{PATH,HOME,USER,TMPDIR},timeout:25000,encoding:'utf8',stdio:'pipe'};
const cold=new URL('../examples/'+mode+'/',import.meta.url);
const source=readFileSync(new URL('label.js',cold),'utf8');
const style=readFileSync(new URL('App.css',cold),'utf8');

for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web';
  const app=join(root,platform);
  cpSync(cold,app,{recursive:true});
  const flags=['--project',app,'--platform',platform,...(web?[]:['--device',id])];
  const events=[],steps=[];
  const child=spawn(process.execPath,[cli,'dev',...(chunks?['--chunks']:[]),...flags,'--bundler',bundler,'--json'],{stdio:['ignore','pipe','pipe']});
  const exit=once(child,'exit');
  child.stderr.resume();
  createInterface({input:child.stdout}).on('line',line=>{
    const data=JSON.parse(line).data;
    if (data) events.push(data);
  });
  const browser='spinon-hot-'+randomUUID();
  const agent=(...args)=>execFileSync(process.env.AGENT_BROWSER_BIN||'agent-browser',['--session',browser,...args],options);
  let open=false;
  async function until(label,fn,timeout=35000){
    const end=Date.now()+timeout;
    do {
      const value=fn();
      if (value) return value;
      if (child.exitCode!==null) break;
      await sleep(280);
    } while (Date.now()<end);
    assert.fail(platform+' '+label+' '+events.slice(-10).map(item=>item.type+'@'+item.generation).join(','));
  }
  const wait=(type,generation)=>until(type,()=>events.find(e=>e.type===type && e.generation===generation),type==='ready'?900000:35000);
  const save=()=>writeFileSync(app+'.json',JSON.stringify({platform,bundler,...(chunks?{mode}:{}),steps,
    events:events.filter(e=>e.type!=='document-frame').map(({type,generation,code,file,line,column})=>
      ({type,generation,code,...(chunks?{file,line,column}:{})}))},null,2)+'\n');
  const failures=[];
  try {
    const {url,app:appId,session}=await wait('ready',1);
    const host=web?null:mobileInput(platform,appId,id,socket);
    if (web) {
      open=true;
      agent('open',url);
      agent('wait','button');
    }
    const change=version=>writeFileSync(join(app,'label.js'),source.replace("'A'","'"+version+"'"));
    async function check(name,generation,label) {
      await wait('document-frame',generation);
      const view=await until(label,()=>{
        if (web) {
          const screen=JSON.parse(agent('eval',"({text:document.querySelectorAll('p')[1]?.textContent,page:performance.timeOrigin})"));
          if (screen.text===label) return screen;
        } else {
          const rows=host.observe('모듈 교체');
          const button=rows.find(n=>n.label==='추가' && n.enabled);
          if (button && rows.some(n=>n.label===label)) return {text:label,frame:button.frame};
        }
      });
      // OS 트리는 새 장면을 보이지만 개발 세션이 그 제출을 아직 읽지 못한 경우를 기록한다.
      let pending=0;
      const tree=await until('inspect '+name,()=>{
        try {
          return JSON.parse(execFileSync(process.execPath,[cli,'inspect','tree',...flags,'--session',session,'--json'],options)).data;
        } catch (error) {
          if (error.status!==8 || JSON.parse(error.stdout).error?.code!=='STALE') throw error;
          pending++;
        }
      },5000);
      assert.equal(tree.generation,generation);
      const instance=view.page??tree.pid;
      const button=tree.nodes.find(n=>n.tag==='button');
      assert.ok(instance && button && !button.disabled);
      const step={name,generation,instance,text:view.text,button:button.node,revision:tree.revision,...(pending?{pending}:{})};
      steps.push(step);
      save();
      if (web) agent('screenshot',app+'-'+name+'.png');
      else host.capture(app+'-'+name+'.png');
      console.log(platform,name,generation,view.text);
      return view;
    }
    function tap(view) {
      if (web) agent('click','button');
      else {
        const {x,y,width,height}=view.frame;
        host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
      }
    }
    if (chunks) {
      const loaded=async generation=>{
        const log=await wait('console',generation);
        assert.equal(log.file,'label.js');
        assert.equal(log.line,1);
        assert.ok(log.column>0);
        assert.equal(events.filter(e=>e.type==='console' && e.generation===generation).length,1);
        assert.ok(!JSON.stringify(log).includes('지연 모듈을 열었습니다'));
      };
      const first=await check('initial',1,'대기');
      assert.ok(!events.some(e=>e.type==='console'));
      if (web) {
        const status=async path=>(await fetch(new URL(path,url))).status;
        assert.equal(await status('/chunks/1/app.js.map'),200);
        assert.equal(await status('/chunks/1/App.jsx'),404);
        assert.equal(await status('/chunks/2/app.js'),404);
      }
      tap(first);
      await check('tap',1,'A');
      await loaded(1);
      writeFileSync(join(app,'label.js'),'export const label = ;');
      await wait('build-error',1);
      await check('invalid',1,'A');
      change('B');
      const next=await check('reset',2,'대기');
      if (web) assert.equal((await fetch(new URL('/chunks/1/app.js',url))).status,404);
      tap(next);
      await check('second',2,'B');
      await loaded(2);
      writeFileSync(join(app,'App.css'),style.replace('#1854c2','#007755'));
      tap(await check('style',3,'대기'));
      await check('last',3,'B');
      await loaded(3);
      assert.equal(steps[0].instance,steps[2].instance);
      assert.notEqual(steps[2].instance,steps[3].instance);
      assert.notEqual(steps[4].instance,steps[5].instance);
      assert.equal(events.filter(e=>e.type==='build-error').length,1);
      assert.ok(!events.some(e=>e.type==='runtime-error'||e.type==='refresh-accepted'));
      continue;
    }
    tap(await check('initial',1,'A 0'));
    await check('tap',1,'A 1');
    change('B');
    await wait('refresh-accepted',2);
    await check('first',2,'A→B A 수락 1');
    writeFileSync(join(app,'App.css'),style.replace('#1854c2','#007755'));
    await wait(web?'style-available':'style-update',3);
    await check('style',3,'A→B A 수락 1');
    change('C');
    await wait('refresh-accepted',4);
    await check('second',4,'B→C B 수락 1');
    change('D');
    await wait('refresh-fallback',5);
    await check('reset',5,'D 0');
    change('E');
    await wait('refresh-accepted',6);
    await check('recovery',6,'D→E D 수락 0');
    for (const item of steps.slice(1,5)) {
      assert.equal(item.instance,steps[0].instance);
      assert.equal(item.button,steps[0].button);
    }
    assert.notEqual(steps[5].instance,steps[0].instance);
    assert.equal(steps[6].instance,steps[5].instance);
    assert.equal(events.filter(e=>e.type==='refresh-fallback').length,1);
    assert.ok(!events.some(e=>e.type==='runtime-error'||e.type==='build-error'));
  } catch (error) {
    failures.push(error);
  } finally {
    // 기록 저장과 서버 종료 중 하나가 실패해도 이 검사에서 연 세션은 닫는다.
    const stop=async()=>{
      if (child.exitCode===null && !child.signalCode) child.kill('SIGINT');
      await exit;
    };
    const close=()=>{if (open) agent('close');};
    const results=await Promise.allSettled([save,stop,close].map(async task=>task()));
    for (const result of results) if (result.status==='rejected') failures.push(result.reason);
    if (failures.length===1) throw failures[0];
    if (failures.length>1) throw new AggregateError(failures,'모듈 교체 검사와 종료 중 오류가 발생했습니다.');
  }
}
