import assert from 'node:assert/strict';
import {execFile,execFileSync} from 'node:child_process';
import {randomBytes} from 'node:crypto';
import {once} from 'node:events';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {promisify} from 'node:util';
import {mobile} from './record-host.mjs';
import {createProject} from './integrated-project.mjs';
import {adb,simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler,framework]=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET);
assert.ok(['vite','rspack'].includes(bundler) && ['react','vue','svelte'].includes(framework));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const root=resolve(dir),cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
mkdirSync(root,{mode:0o700});
const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
const restricted={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,ios,...args],restricted);
const reverse=(...args)=>execFileSync(adb,['-s',android,'reverse',...args],restricted);
const save=(name,value)=>writeFileSync(join(root,name+'.json'),JSON.stringify(value,null,2)+'\n');

function browser(origin,token) {
  const agent=async(...args)=>(await promisify(execFile)(process.env.AGENT_BROWSER_BIN||'agent-browser',
    ['--session','spinon-host-'+token,...args],restricted)).stdout;
  const js=async code=>JSON.parse(await agent('eval',code));
  return {
    async start(){
      await agent('open',origin+'/');
      return js('({version:navigator.userAgent,locale:navigator.language,scale:devicePixelRatio,viewport:[innerWidth,innerHeight]})');
    },
    observe:()=>js("Array.from(document.querySelectorAll('#app p,button'),el=>({tag:el.localName,label:el.textContent,enabled:!el.disabled}))"),
    capture:path=>agent('screenshot',path),
    click:()=>agent('click','button'),
    async resume(){
      await agent('tab','new','about:blank');
      await sleep(500);
      await agent('tab','t1');
    },
    close:()=>agent('close'),
  };
}

for(const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web',apple=platform==='ios';
  const app=join(root,platform+'-app'),out=join(root,platform);
  const load=file=>readFileSync(join(out,file));
  const token='sync_'+randomBytes(6).toString('hex');
  const wire=[];
  let aborted=false;
  const server=createServer(async(req,res)=>{
    if(web && req.url==='/') return res.writeHead(200,{'Content-Type':'text/html; charset=utf-8'}).end(load('index.html'));
    if(web && req.url==='/app.js') return res.writeHead(200,{'Content-Type':'text/javascript'}).end(load('app.js'));
    if(web && req.url==='/favicon.ico') return res.writeHead(204).end();
    const chunks=[];
    for await(const chunk of req) chunks.push(chunk);
    const data=Buffer.concat(chunks);
    wire.push({method:req.method,path:req.url,body:data.toString('hex')});
    res.setHeader('Cache-Control','no-store');
    if (req.url==='/hold') res.once('close',()=>{aborted=true;});
    else if (req.url==='/seen') res.writeHead(wire.some(x=>x.path==='/hold')?204:425).end();
    else if (req.url==='/retry') res.writeHead(503).end('재시도');
    else if (req.url.startsWith('/note?')) res.writeHead(201,{'X-Record':'73'}).end(data);
    else res.writeHead(404).end();
  });
  server.listen(0,'127.0.0.1');
  await once(server,'listening');
  const origin='http://127.0.0.1:'+server.address().port;
  const forward='tcp:'+server.address().port;
  let host,connected=false;
  try {
    const config=createProject(app,framework,origin,token);
    const result=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--platform',platform,
      '--out',out,'--bundler',bundler,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
    assert.equal(result.bundler,bundler);
    assert.equal(result.framework,framework==='react'?undefined:framework);
    for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
    if(apple) assert.ok(!sim('listapps').includes('dev.spinon.preview.'));
    if(platform==='android') {
      reverse('--no-rebind',forward,forward);
      connected=true;
    }
    host=web?browser(origin,token):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
    const device=await host.start();
    save(platform+'-build',{device,framework,bundler,config,files:result.files});
    async function observe(stage,message,enabled) {
      let rows;
      for(let i=0;i<15;i++){
        await sleep(i?300:550);
        rows=await host.observe('기록 동기화');
        if(rows.some(row=>row.label===message || row.label?.startsWith('실패 '))) break;
      }
      const buttons=rows.filter(row=>row.tag==='button'||row.role?.endsWith('Button'));
      const name=platform+'-'+stage;
      save(name,{rows,wire,aborted});
      await host.capture(join(root,name+'.png'));
      console.log(platform,stage,rows.map(x=>x.label).filter(Boolean).join('|'));
      assert.equal(buttons.length,1);
      assert.equal(buttons[0].enabled,enabled);
      assert.ok(rows.some(row=>row.label===message));
      return buttons[0];
    }
    async function click(button){
      if(web) return host.click();
      const {x,y,width,height}=button.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    await click(await observe('initial','대기',true));
    await observe('saved','저장 완료 17',false);
    if(web) await host.resume();
    else {
      if(apple) execFileSync(IDB||'idb',['--companion',socket,'ui','button','HOME'],restricted);
      else host.android('input','keyevent','3');
      await sleep(1350);
      if(apple) sim('launch',device.app);
      else host.android('am','start','-n',device.app+'/dev.spinon.counter.SpinonActivity');
      await sleep(650);
    }
    await click(await observe('resumed','복원 완료 20',true));
    await observe('cleared','삭제 완료 23',false);
    assert.equal(aborted,true);
    const seen=wire.filter(row=>row.path==='/seen');
    assert.ok(seen.length && seen.every(x=>x.method==='GET'&&!x.body));
    assert.deepEqual(wire.filter(row=>row.path!=='/seen'),[
      {method:'GET',path:'/hold',body:''},
      {method:'GET',path:'/retry',body:''},
      {method:'POST',path:'/note?q=%EC%84%9C%EC%9A%B8+73',body:'0001497fff'},
    ]);
  } finally {
    try {if(host) await host.close();}
    finally {
      server.close();
      server.closeAllConnections();
      if (connected) reverse('--remove',forward);
    }
  }
}
