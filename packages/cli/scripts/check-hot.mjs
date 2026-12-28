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

const [output,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i);
assert.ok(output && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
const root=resolve(output);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const {PATH,HOME,USER,TMPDIR}=process.env;
const options={env:{PATH,HOME,USER,TMPDIR},timeout:25000,encoding:'utf8',stdio:'pipe'};
const cold=new URL('../examples/hot/',import.meta.url);
const source=readFileSync(new URL('label.js',cold),'utf8');
const style=readFileSync(new URL('App.css',cold),'utf8');

for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web';
  const app=join(root,platform);
  cpSync(cold,app,{recursive:true});
  const flags=['--project',app,'--platform',platform,...(web?[]:['--device',id])];
  const events=[],steps=[];
  const child=spawn(process.execPath,[cli,'dev',...flags,'--bundler',bundler,'--json'],{stdio:['ignore','pipe','pipe']});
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
  const save=()=>writeFileSync(app+'.json',JSON.stringify({platform,bundler,steps,
    events:events.filter(e=>e.type!=='document-frame').map(({type,generation,code})=>({type,generation,code}))},null,2)+'\n');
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
      const tree=JSON.parse(execFileSync(process.execPath,[cli,'inspect','tree',...flags,'--session',session,'--json'],options)).data;
      assert.equal(tree.generation,generation);
      const instance=view.page??tree.pid;
      const button=tree.nodes.find(n=>n.tag==='button');
      assert.ok(instance && button && !button.disabled);
      const step={name,generation,instance,text:view.text,button:button.node,revision:tree.revision};
      steps.push(step);
      save();
      if (web) agent('screenshot',app+'-'+name+'.png');
      else host.capture(app+'-'+name+'.png');
      console.log(platform,name,generation,view.text);
      return view;
    }
    const start=await check('initial',1,'A 0');
    if (web) agent('click','button');
    else {
      const {x,y,width,height}=start.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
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
  } finally {
    save();
    if (child.exitCode===null && !child.signalCode) child.kill('SIGINT');
    if (open) agent('close');
    await exit;
  }
}
