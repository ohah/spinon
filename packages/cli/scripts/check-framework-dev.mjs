// 실제 개발 서버에 연결한 별도 브라우저와 가상 기기에서만 실행한다.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { mobileInput } from './record-host.mjs';
import { watchInterrupt } from './dev-interrupt.mjs';

const [path,android,ios,socket,bundler='vite',option] = process.argv.slice(2);
assert.ok(['vite','rspack'].includes(bundler));
const nested=option==='--nested';
assert.ok((nested || !option) && path && socket);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
const root = resolve(path);
mkdirSync(root,{mode:0o700});
const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run = (...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,'--json'])).data;
const read = path=>readFileSync(path,'utf8');

async function check(framework,platform,id) {
  const name = framework+'-'+platform;
  const web = platform==='web';
  const project = join(root,name);
  const {entry} = run('create',project,'--framework',framework);
  const flags = ['--project',project,'--platform',platform,...(web ? [] : ['--device',id])];
  const source=nested ? 'card/Panel.'+framework : entry;
  const file = join(project,source);
  const css = join(project,'App.css');
  const module=nested ? 'card/label.js' : entry;
  let original=read(join(project,entry));
  const valid="// one\n// two\nexport const label = '출석 기록';";
  if (nested) {
    const component=path=>(framework==='vue'?'<script setup>':'<script>')+
      '\nimport Panel from "'+path+'.'+framework+'"\n</script>\n'+
      (framework==='vue'?'<template><Panel /></template>':'<Panel />');
    for (const dir of ['card','other']) mkdirSync(join(project,dir));
    writeFileSync(join(project,entry),component('./other/Panel'));
    writeFileSync(join(project,'other/Panel.'+framework),component('../card/Panel'));
    writeFileSync(join(project,module),valid);
    original=original.replace('./icon.png','../icon.png').replace('\n',"\nimport './label.js';\n");
    writeFileSync(file,original);
  }
  const events = [];
  const child = spawn(process.execPath,[cli,'dev',...flags,'--bundler',bundler,'--json'],{stdio:['ignore','pipe','pipe']});
  const exit = once(child,'exit');
  const {signal,finish}=watchInterrupt(web);
  child.stderr.resume();
  createInterface({input:child.stdout}).on('line',line=>{
    const data=JSON.parse(line).data;
    if (!data) return;
    const {type,generation,code,file,line:row,column,bundler:compiler} = data;
    events.push({type,generation,code,file,row,column,compiler,...(type==='ready' && {app:data.app,url:data.url,session:data.session})});
  });
  async function until(label,fn,timeout=20000) {
    const end=Date.now()+timeout;
    do {
      signal.throwIfAborted();
      const value=fn();
      if (value) return value;
      if (child.exitCode!==null) break;
      await sleep(170,undefined,{signal});
    } while (Date.now()<end);
    assert.fail(name+' '+label+' '+events.slice(-10).map(e=>e.type+'@'+e.generation).join(','));
  }
  const wait = (type,generation)=>until(type,()=>events.find(e=>e.type===type && e.generation===generation),
    type==='ready' ? 1200000 : 30000);
  const sessionName = 'spinon-dev-'+randomUUID();
  const {PATH,HOME,USER,TMPDIR} = process.env;
  const agent = (...args)=>execFileSync(process.env.AGENT_BROWSER_BIN||'agent-browser',
    ['--session',sessionName,...args],{env:{PATH,HOME,USER,TMPDIR},timeout:30000,encoding:'utf8'});
  const failures=[];
  let opened=false;
  const steps=[];
  const oldTitle='출석 기록',newTitle='수정 완료';
  try {
    const {app,url,session}=await wait('ready',1);
    assert.equal((await wait('built',1)).compiler,bundler);
    const host=web ? null : mobileInput(platform,app,id,socket);
    if (web) {
      opened=true;
      agent('open',url);
    } else await wait('submitted',1);
    async function notice(stage,expected) {
      const alert=await until(stage,()=>{
        let text;
        if (web) text=JSON.parse(agent('eval',"document.querySelector('[data-spinon-diagnostic]')?.textContent || ''"));
        else if(platform==='android') text=host.observe().find(r=>r.label?.includes(expected))?.label;
        else {
          const rows=JSON.parse(execFileSync(process.env.IDB||'idb',['--companion',socket,'ui','describe-all'],
            {env:{PATH,HOME,USER,TMPDIR},timeout:15000,encoding:'utf8',stdio:'pipe'}));
          if (!rows.some(r=>r.role==='AXApplication' && r.AXLabel==='스피논')) return;
          text=rows.find(r=>r.AXLabel?.includes(expected))?.AXLabel;
        }
        if (text?.includes(expected)) return text;
      },35000);
      assert.doesNotMatch(alert,/PRIVATE|card\/|other\//);
      if (!web) host.capture(project+'-'+stage+'.png');
      return alert;
    }
    async function observe(stage,generation,title,typed) {
      await wait('document-frame',generation);
      const screen=await until(stage,()=>{
        if (web) {
          const data=JSON.parse(agent('eval',`({
            title:document.querySelector('.title')?.textContent,
            value:document.querySelector('input')?.value,
            status:document.querySelector('.status')?.textContent,
            alert:document.querySelector('[data-spinon-diagnostic]')?.textContent,
            page:performance.timeOrigin
          })`));
          if (data.title!==title || data.value!==(typed?'73':'') ||
              (stage==='error' ? !data.alert?.includes(module.split('/').at(-1)) : data.alert)) return;
          return data;
        }
        const rows=host.observe(title);
        const input=rows.find(row=>['AXTextField','android.widget.EditText'].includes(row.role));
        if (!input || !rows.some(row=>row.label===title)) return;
        const status=typed ? '입력 73' : '기록 없음';
        if (!rows.some(row=>row.label===status)) return;
        return {title,status,value:input.value,frame:input.frame};
      });
      assert.equal(screen.status,typed ? '입력 73' : '기록 없음');
      assert.ok(typed ? screen.value==='73' : [null,'','번호'].includes(screen.value));
      // OS의 편집값은 CLI의 다음 프레임 수집보다 먼저 바뀔 수 있다.
      const tree=await until('inspect '+stage,()=>{
        const snapshot=run('inspect','tree',...flags,'--session',session);
        if (stage==='typed' && (snapshot.revision<=steps[0].revision ||
            snapshot.nodes.find(n=>n.tag==='button')?.disabled)) return;
        return snapshot;
      });
      assert.equal(tree.generation,generation);
      const button=tree.nodes.find(n=>n.tag==='button');
      assert.equal(button.disabled,!typed);
      if (typed) assert.deepEqual(button.background.map(c=>Math.round(c*255)),generation===1?[36,79,202,255]:[5,122,66,255]);
      const instance=screen.page??tree.pid;
      assert.ok(instance);
      const item={stage,generation,instance,revision:tree.revision,input:tree.nodes.find(n=>n.tag==='input').node,
        background:button.background,source:tree.source,...screen};
      steps.push(item);
      return item;
    }
    const first=await observe('initial',1,oldTitle,false);
    if (web) agent('fill','input','73');
    else {
      const {x,y,width,height}=first.frame;
      await host.type(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    await observe('typed',1,oldTitle,true);
    writeFileSync(css,read(css).replace('#244fca','#057a42'));
    await wait(web?'style-available':'style-update',2);
    await observe('style',2,oldTitle,true);
    if (nested) writeFileSync(join(project,module),"// one\n// two\nexport const label = ;");
    else writeFileSync(file,original+'<div>');
    const fault=await wait('build-error',2);
    assert.equal(fault.file,module);
    assert.equal(fault.code,'BUILD');
    const screen=await observe('error',2,oldTitle,true);
    if (nested) {
      assert.deepEqual([fault.row,fault.column],[3,22]);
      screen.alert=await notice('build','label.js:3:22');
      writeFileSync(join(project,module),valid);
    }
    writeFileSync(file,original.replace(oldTitle,newTitle));
    await wait('reloaded',3);
    if (!web) await wait('submitted',3);
    const fixed=await observe('fixed',3,newTitle,false);
    for (const step of steps.slice(1,4)) {
      assert.equal(step.instance,first.instance);
      assert.equal(step.input,first.input);
    }
    assert.notEqual(fixed.instance,first.instance);
    writeFileSync(file,original.replace('\n',"\nthrow new Error('PRIVATE');\n"));
    const runtime=await wait('runtime-error',4);
    assert.equal(runtime.file,source);
    assert.equal(runtime.row,2);
    if (nested) {
      assert.ok(runtime.column>=1);
      runtime.alert=await notice('runtime','Panel.'+framework+':2:'+runtime.column);
    }
    writeFileSync(file,original);
    await wait('reloaded',5);
    if (!web) await wait('submitted',5);
    await observe('recovery',5,oldTitle,false);
    assert.equal(events.filter(e=>e.type==='runtime-error').length,1);
    assert.ok(!events.some(e=>e.type?.startsWith('refresh-')));
  } catch(error) {
    failures.push(error);
  } finally {
    const stop=async()=>{
      if (child.exitCode===null && child.signalCode===null) child.kill('SIGINT');
      assert.equal((await exit)[0],0);
    };
    const close=()=>{if (opened) agent('close');};
    await finish(failures,[stop,close]);
  }
  const {sessions}=run('sessions','--project',project,'--platform',platform);
  assert.deepEqual(sessions,[]);
  const summary=events.filter(e=>e.type!=='document-frame').map(({type,generation,code,file,row,column,alert})=>({type,generation,code,file,row,column,alert}));
  writeFileSync(project+'.json',JSON.stringify({framework,platform,bundler,events:summary,steps},null,2)+'\n',{flag:'wx'});
  console.log(name,'7단계 확인');
}

for (const framework of ['vue','svelte']) {
  for (const [platform,id] of [['web'],['android',android],['ios',ios]]) await check(framework,platform,id);
}
