import assert from 'node:assert/strict';
import { execFile,execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { copyFileSync,mkdirSync,readFileSync,writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { join,resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { mobile } from './record-host.mjs';
import { adb,simctl } from '../src/common.mjs';

const [out,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.ok(out && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const {PATH,HOME,USER,TMPDIR,IDB}=process.env;
const options={env:{PATH,HOME,USER,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const root=resolve(out),app=join(root,'app');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const redirect=(...args)=>execFileSync(adb,['-s',android,'reverse',...args],options);
const save=(name,value)=>writeFileSync(join(root,name+'.json'),JSON.stringify(value,null,2)+'\n');
copyFileSync(new URL('./external-input.jsx',import.meta.url),join(app,'App.jsx'));
writeFileSync(join(app,'App.css'),'body {margin:0; color:#133456; background:white} .page {padding:24px} p, a {display:block;font-size:21px;line-height:40px;margin:0 0 20px} a {color:#095fcc}');
const received=[];
const server=createServer((req,res)=>{
  if(!req.url.startsWith('/open/')) {res.writeHead(404).end();return;}
  received.push({url:req.url,method:req.method});
  res.writeHead(200,{'Content-Type':'text/html; charset=utf-8','Cache-Control':'no-store'})
    .end('<!doctype html><title>링크 도착</title><h1>외부 화면 42</h1>');
});
server.listen(0,'127.0.0.1');
await once(server,'listening');
const port=server.address().port;
const spec='tcp:'+port;
redirect('--no-rebind',spec,spec);
try{
  for(const [platform,id] of [['web'],['android',android],['ios',ios]]){
    const web=platform==='web',apple=platform==='ios',dir=join(root,platform);
    const path='/open/'+platform+'?item=42',allowed='http://127.0.0.1:'+port+path+'#one';
    writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx',externalLinks:[allowed]}));
    writeFileSync(join(app,'links.js'),'export const allowed='+JSON.stringify(allowed)+',blocked='+JSON.stringify(allowed.replace('item=42','item=43'))+';');
    const result=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--bundler',bundler,
      '--platform',platform,'--out',dir,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
    save(platform+'-build',{bundler,allowed,files:result.files});
    const load=name=>readFileSync(join(dir,name));
    const expected=[{url:path,method:'GET'}];
    if(web){
      const appServer=createServer((req,res)=>{
        if(req.url==='/') res.writeHead(200,{'Content-Type':'text/html'}).end(load('index.html'));
        else if(req.url==='/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(load('app.js'));
        else res.writeHead(404).end();
      });
      const session='spinon-external-'+randomUUID();
      const agent=async(...args)=>(await promisify(execFile)('agent-browser',['--session',session,...args],options)).stdout;
      try{
        appServer.listen(0,'127.0.0.1');
        await once(appServer,'listening');
        await agent('open','http://127.0.0.1:'+appServer.address().port+'/');
        await agent('wait','a[href="#list"]');
        const initial=await agent('snapshot');
        save('web-initial',{initial});
        assert.ok(initial.includes('link "내부 이동"'));
        await agent('click','a[href="#list"]');
        const tree=await agent('snapshot');
        assert.ok(tree.includes('앱 안에서 이동') && received.length===0);
        await agent('click','a[href="'+allowed+'"]');
        const url=(await agent('get','url')).trim();
        const arrived=await agent('snapshot');
        save('web-result',{tree,url,arrived,received});
        assert.equal(url,allowed);
        assert.ok(arrived.includes('외부 화면 42'));
        assert.deepEqual(received,expected);
        console.log(platform,'직접 이동 확인');
      }finally{appServer.close();await agent('close');}
      continue;
    }
    const own=mobile(platform,dir,JSON.parse(load('preview.json')),id,socket);
    const appleRows=()=>JSON.parse(execFileSync(IDB||'idb',['--companion',socket,'ui','describe-all'],options))
      .map(({AXLabel:label,role,frame,enabled})=>({label,role,frame,enabled}));
    const here=()=>received.filter(r=>r.url.startsWith('/open/'+platform));
    async function select(stage,heading,action,confirm=false){
      let rows,button;
      const observations=[],start=performance.now();
      for(let i=0;i<(stage==='start'?24:9);i++){
        await sleep(i?260:600);
        rows=apple?appleRows():own.observe();
        observations.push({ms:Math.round(performance.now()-start),count:rows.length});
        button=rows.find(r=>r.label===action && r.enabled);
        if(rows.some(r=>r.label===heading) && button) break;
      }
      if(apple) assert.ok(rows.some(r=>r.role==='AXApplication' && r.label==='스피논'));
      save(platform+'-'+stage,{rows,received:here(),observations});
      own.capture(join(root,platform+'-'+stage+'.png'));
      assert.ok(rows.some(r=>r.label===heading) && button,rows.map(r=>r.label).join(' '));
      if(confirm) assert.ok(rows.some(r=>r.label===allowed));
      assert.equal(here().length,0);
      console.log(platform,stage,action);
      const {x,y,width,height}=button.frame;
      own.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
    }
    try{
      const device=own.start();
      await select('start','준비','내부 이동');
      await select('internal','앱 안에서 이동','미등록 주소');
      await select('blocked','허용하지 않은 링크','닫기');
      await select('after-block','앱 안에서 이동','등록 주소');
      await select('cancel','외부 앱에서 열기','취소',true);
      await select('again','앱 안에서 이동','등록 주소');
      await select('accept','외부 앱에서 열기','열기',true);
      for(let i=0;i<18 && !here().length;i++) await sleep(320);
      await sleep(1000);
      const focus=apple?'':own.android('dumpsys','window').split('\n').find(s=>s.includes('mCurrentFocus='));
      const other=apple?appleRows().some(r=>r.role==='AXApplication' && r.label==='Safari'):
        /com\.android\.chrome\//.test(focus);
      const firstRun=!!focus?.includes('chrome.browser.firstrun.FirstRunActivity');
      save(platform+'-result',{browser:other,firstRun,received:here()});
      console.log(platform,'브라우저',other,'요청',here().length);
      assert.ok(other);
      if(here().length || !firstRun) assert.deepEqual(here(),expected);
      if(apple) execFileSync('xcrun',[...simctl,'launch',ios,device.app],options);
      else own.android('am','start','-W','-n',device.app+'/dev.spinon.counter.SpinonActivity');
      let rows;
      for(let i=0;i<10;i++){
        await sleep(350);
        rows=own.observe('링크 검사');
        if(rows.some(r=>r.label==='앱 안에서 이동')) break;
      }
      save(platform+'-return',{rows,received:here()});
      own.capture(join(root,platform+'-return.png'));
      assert.ok(rows.some(r=>r.label==='앱 안에서 이동'));
      console.log(platform,'기존 앱 복귀 확인');
    }finally{own.close();}
  }
  assert.ok(received.every(r=>r.url.endsWith('?item=42')));
  save('server',received);
}finally{
  redirect('--remove',spec);
  server.close();
  server.closeAllConnections();
}
