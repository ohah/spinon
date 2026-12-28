import assert from 'node:assert/strict';
import { execFile, execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { cpSync,mkdirSync,readFileSync,symlinkSync,writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { resolve,join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { simctl } from '../src/common.mjs';
import { digest } from '../src/graph-files.mjs';
import { mobile } from './record-host.mjs';

const [dir,android,ios,socket,bundler='vite',framework='react']=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const root=resolve(dir), app=join(root,'app');
mkdirSync(root,{mode:0o700});
assert.ok(['react','svelte','react-router','vue-router','tanstack-router'].includes(framework));
const adapter=framework!=='react';
cpSync(new URL('../examples/incoming'+(adapter?'-'+framework:'')+'/',import.meta.url),app,{recursive:true});
if (framework.endsWith('-router')) {
  const modules=framework==='tanstack-router'?['@tanstack/history','@tanstack/react-router']:[framework];
  for (const name of modules) {
    mkdirSync(join(app,'node_modules',name,'..'),{recursive:true});
    symlinkSync(fileURLToPath(new URL('../node_modules/'+name,import.meta.url)),join(app,'node_modules',name),'dir');
  }
}
const scheme='spinon-test-'+randomUUID().slice(0,12);
const config=join(app,'spinon.json');
writeFileSync(config,JSON.stringify({...JSON.parse(readFileSync(config)),linkScheme:scheme}));
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
const restricted={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const chrome=['--session',scheme];
const ui=(...args)=>execFileSync(IDB||'idb',['--companion',socket,'ui',...args],restricted);
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,ios,...args],restricted);
const first='/feed/42?tab=comments', list='/feed?q=1&q=2#list';
for(const [platform,id] of [['web'],['android',android],['ios',ios]]){
  const out=join(root,platform);
  const build=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--out',out,
    '--platform',platform,'--bundler',bundler,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
  const load=name=>readFileSync(join(out,name));
  for(const f of build.files) assert.equal(digest(load(f.name)),f.sha256);
  if (framework.endsWith('-router')) {
    const sources=JSON.parse(load('app.js.map')).sources;
    const modules=framework==='tanstack-router'?['@tanstack/history','@tanstack/react-router','@tanstack/router-core']:[framework];
    for (const name of modules) assert.ok(sources.some(path=>path.includes(name+'/')),name);
    assert.equal(sources.some(path=>path.includes(framework==='vue-router'?'@vue/runtime-dom/':'react-dom/')),platform==='web');
  }
  const save=(stage,value)=>writeFileSync(join(root,platform+'-'+stage+'.json'),JSON.stringify(value,null,2)+'\n');
  const picture=stage=>join(root,platform+'-'+stage+'.png');
  if(platform==='web'){
    const server=createServer((req,res)=>{
      if(req.url===first) res.writeHead(200,{'Content-Type':'text/html'}).end(load('index.html'));
      else if(req.url==='/feed/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(load('app.js'));
      else res.writeHead(404).end();
    });
    const agent=async(...args)=>(await promisify(execFile)('agent-browser',[...chrome,...args],restricted)).stdout;
    try{
      server.listen(0,'127.0.0.1');
      await once(server,'listening');
      await agent('open','http://127.0.0.1:'+server.address().port+first);
      let previous;
      for(const stage of ['direct','reload']){
        if(previous) await agent('reload');
        const state=JSON.parse(await agent('eval','({path:location.pathname+location.search,labels:[...document.querySelectorAll("p,button")].map(el=>el.textContent),state:history.state,version:navigator.userAgent})'));
        save(stage,state);
        await agent('screenshot',picture(stage));
        assert.equal(state.path,first);
        assert.deepEqual(state.labels,['링크 기록','상세 42',first,'방문 1']);
        if(previous) assert.deepEqual(state.state,previous.state);
        previous=state;
        console.log(platform,stage,state.path);
      }
      if (adapter) {
        await agent('click','a');
        for (const [stage,path,title,visit] of [['link',list,'목록','방문 2'],['return',first,'상세 42','방문 1']]) {
          if (path===first) await agent('back');
          await agent('wait','--text',title);
          const state=JSON.parse(await agent('eval','({path:location.pathname+location.search+location.hash,labels:[...document.querySelectorAll("p")].map(el=>el.textContent),state:history.state})'));
          save(stage,state);
          await agent('screenshot',picture(stage));
          assert.equal(state.path,path);
          assert.deepEqual(state.labels,['링크 기록',title,path,visit]);
          if (path===first) {
            // Vue Router는 직전 항목에 앞으로 갈 주소와 이동 직전 스크롤을 기록한다.
            const want=framework==='vue-router'?{...previous.state,forward:list,scroll:{left:0,top:0}}:previous.state;
            assert.deepEqual(state.state,want);
          }
          console.log(platform,stage,state.path);
        }
      }
      save('build',{bundler,files:build.files});
    } finally {server.close();await agent('close');}
    continue;
  }
  const pkg=JSON.parse(load('preview.json')), apple=platform==='ios';
  const host=mobile(platform,out,pkg,id,socket);
  const open=(path,authority='app')=>{
    const url=scheme+'://'+authority+path;
    assert.match(url,/^[a-z0-9:/?=&#%.-]+$/);
    if(apple) sim('openurl',url);
    else assert.match(host.android('am','start','-W','-a','android.intent.action.VIEW','-d',"'"+url+"'",'-p',pkg.id),/Status: ok/);
  };
  // 이 전용 시뮬레이터의 방금 설치한 앱에 대한 OS 열기 대화상자만 선택한다.
  function launchPrompt() {
    const rows=JSON.parse(ui('describe-all'));
    const text=rows.filter(r=>r.role==='AXStaticText').map(r=>r.AXLabel);
    const buttons=rows.filter(r=>r.role==='AXButton');
    if (text.length!==1 || text[0]!=='‘스피논’에서 열겠습니까?' || buttons.length!==2) return false;
    if (!buttons.some(r=>r.AXLabel==='취소')) return false;
    const action=buttons.find(r=>r.AXLabel==='열기' && r.enabled);
    if (!action) return false;
    return {text,buttons:buttons.map(r=>r.AXLabel),frame:action.frame};
  }
  async function confirmLaunch(stage,attempt) {
    const first=launchPrompt();
    if (!first) return false;
    await sleep(360);
    const stable=launchPrompt();
    if (!stable || JSON.stringify(stable)!==JSON.stringify(first)) return false;
    save(stage+'-prompt'+(attempt?'-retry':''),stable);
    const {x,y,width,height}=stable.frame;
    host.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
    return true;
  }
  async function frame(stage,title,path,back){
    let rows,attempts=0,after=0;
    for(let i=0;i<14;i++){
      await sleep(i?300:680);
      rows=host.observe('링크 기록');
      if(apple && !rows.length && attempts<2 && Date.now()>=after &&
          ['cold','warm','repeat','unknown','invalid'].includes(stage) && await confirmLaunch(stage,attempts)) {
        attempts++;
        after=Date.now()+1500;
      }
      if(rows.some(r=>r.label===title) && rows.some(r=>r.label===path)) break;
    }
    save(stage,rows);
    host.capture(picture(stage));
    const has=label=>rows.some(r=>r.label===label);
    const visit=rows.find(r=>r.label?.startsWith('방문 '))?.label;
    console.log(platform,stage,title,visit);
    assert.ok(visit && has(title) && has(path),rows.map(r=>r.label).join(' '));
    assert.equal(has('이전 화면'),back);
    return visit;
  }
  const back=()=>apple?ui('swipe','2','466','282','466','--duration','0.34','--delta','12'):host.android('input','keyevent','4');
  try{
    const device=host.start();
    save('build',{bundler,device,scheme,files:build.files});
    const home=await frame('normal','홈','/',false);
    if (adapter) {
      const link=host.observe('링크 기록').find(row=>row.label==='목록 열기');
      assert.ok(link?.enabled);
      const {x,y,width,height}=link.frame;
      host.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
      assert.notEqual(await frame('link','목록',list,true),home);
      back();
      assert.equal(await frame('return','홈','/',false),home);
    }
    if(apple) sim('terminate',pkg.id);
    else host.android('am','force-stop',pkg.id);
    open(first);
    const start=await frame('cold','상세 42',first,false);
    open(list);
    const second=await frame('warm','목록',list,true);
    assert.notEqual(start,second);
    open(list);
    assert.equal(await frame('repeat','목록',list,true),second);
    back();
    assert.equal(await frame('back','상세 42',first,false),start);
    if(apple) ui('button','HOME');
    else host.android('input','keyevent','3');
    await sleep(1200);
    open('/unknown');
    await frame('unknown','경로 없음','/missing',true);
    back();
    assert.equal(await frame('restored','상세 42',first,false),start);
    open('/feed/%2e%2e/feed');
    await frame('invalid','경로 없음','/missing',true);
    back();
    assert.equal(await frame('final','상세 42',first,false),start);
  } finally {host.close();}
}
