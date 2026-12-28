import assert from 'node:assert/strict';
import {execFileSync,execFile} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {once} from 'node:events';
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {createServer} from 'node:http';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {promisify} from 'node:util';
import {mobile} from './record-host.mjs';
import {simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler='vite',mode='active']=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(['active','disabled'].includes(mode));
const root=resolve(dir), app=join(root,'app'),disabled=mode==='disabled';
mkdirSync(root,{mode:0o700});
cpSync(new URL('../examples/platform/',import.meta.url),app,{recursive:true});
if (disabled) {
  const config=join(app,'spinon.json');
  const settings=JSON.parse(readFileSync(config));
  delete settings.platformEvents;
  writeFileSync(config,JSON.stringify(settings));
}
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
const restricted={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const ui=(...args)=>execFileSync(IDB||'idb',['--companion',socket,'ui',...args],restricted);
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,ios,...args],restricted);
const save=(name,value)=>writeFileSync(join(root,name+'.json'),JSON.stringify(value,null,2)+'\n');
for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  if (disabled && platform==='web') continue;
  const out=join(root,platform);
  const result=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--out',out,
    '--platform',platform,'--bundler',bundler,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
  const load=name=>readFileSync(join(out,name));
  for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  if(platform==='web'){
    const server=createServer((req,res)=>{
      if(req.url==='/') res.writeHead(200,{'Content-Type':'text/html'}).end(load('index.html'));
      else if(req.url==='/app.js') res.writeHead(200,{'Content-Type':'text/javascript'}).end(load('app.js'));
      else res.writeHead(404).end();
    });
    const session='state-'+randomUUID();
    const agent=async(...args)=>(await promisify(execFile)('agent-browser',['--session',session,...args],restricted)).stdout;
    try {
      server.listen(0,'127.0.0.1');
      await once(server,'listening');
      await agent('open','http://127.0.0.1:'+server.address().port+'/');
      for(const stage of ['initial','resume']){
        if (stage==='resume') {
          await agent('tab','new','about:blank');
          await sleep(400);
          await agent('tab','t1');
        }
        await agent('wait','--text','web 활성');
        if (stage==='initial') await agent('fill','input','73');
        await agent('wait','--text','입력 73');
        const state=JSON.parse(await agent('eval','({labels:[...document.querySelectorAll("p")].map(p=>p.textContent),version:navigator.userAgent,visible:document.visibilityState})'));
        save('web-'+stage,state);
        await agent('screenshot',join(root,'web-'+stage+'.png'));
        assert.equal(state.visible,'visible');
        assert.deepEqual(state.labels,['화면 상태','web 활성','여백 미상','키보드 미상',
          stage==='initial'?'활성':'활성 정지 활성','해제 후 0','입력 73']);
        console.log('web',stage,state.labels[4]);
      }
      save('web-build',{bundler,files:result.files});
    } finally {server.close();await agent('close');}
    continue;
  }
  const apple=platform==='ios';
  // 같은 접근성 이름을 쓰는 다른 시험 앱의 화면이나 키 입력이 섞이지 않게 한다.
  if (apple) assert.ok(!sim('listapps').includes('dev.spinon.preview.'),'다른 시험 앱을 확인하세요.');
  const host=mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=host.start();
    save(platform+'-build',{device,bundler,files:result.files});
    const title=disabled?'화면 상태 미지원':'화면 상태';
    function tap({frame:{x,y,width,height}}) {
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    async function capture(stage,expected) {
      let rows,labels;
      for (let i=0;i<9;i++) {
        await sleep(i?350:850);
        rows=host.observe(title);
        labels=rows.map(r=>r.label);
        if (labels.includes(title) && expected(labels)) break;
      }
      const name=platform+'-'+stage;
      save(name,rows);
      host.capture(join(root,name+'.png'));
      console.log(platform,stage,labels.join('|'));
      assert.ok(labels.includes(title) && expected(labels));
      if (!disabled) {
        assert.ok(labels.includes(platform+' 활성') && labels.includes('해제 후 0'));
        const [top,right,bottom,left]=labels.find(s=>s?.startsWith('여백 ')).split(' ').slice(1).map(Number);
        assert.ok(top>0 && bottom>0 && left===0 && right===0);
        const frame=rows.find(row=>row.label===title).frame;
        const scale=apple?1:device.scale;
        assert.ok(Math.abs(frame.y/scale-top-24)<2);
        assert.ok(Math.abs(frame.x/scale-left-24)<2);
      }
      return rows;
    }
    if (disabled) {await capture('unavailable',()=>true);continue;}
    const hidden=labels=>labels.includes('키보드 0');
    const rows=await capture('initial',hidden);
    const field=rows.find(r=>r.role==='AXTextField' || r.role.endsWith('.EditText'));
    assert.ok(field);
    tap(field);
    const shown=labels=>labels.some(s=>s?.startsWith('키보드 ') && Number(s.slice(4))>0);
    await capture('keyboard',shown);
    if (apple) ui('text','73');
    else host.android('input','text','73');
    const edited=await capture('edit',labels=>shown(labels) && labels.includes('입력 73'));
    assert.ok(edited.some(row=>row.role===field.role && row.value==='73'));
    if (apple) tap(rows.find(row=>row.label===title));
    else {
      assert.ok(host.android('dumpsys','input_method').includes('mInputShown=true'));
      host.android('input','keyevent','4');
    }
    await capture('dismiss',labels=>hidden(labels) && labels.includes('입력 73'));
    if(apple) ui('button','HOME');
    else host.android('input','keyevent','3');
    await sleep(1250);
    if(apple) sim('launch',device.app);
    else host.android('am','start','-W','-n',device.app+'/dev.spinon.counter.SpinonActivity');
    await capture('resume',labels=>labels.includes('입력 73') && labels.some(s=>s?.endsWith('활성 정지 활성')));
  } finally {host.close();}
}
