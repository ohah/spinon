import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {browser,mobile} from '../record-host.mjs';
import {simctl} from '../../src/common.mjs';
import {digest} from '../../src/graph-files.mjs';

const [destination,platform,bundler,build,id,socket]=process.argv.slice(2);
const web=platform==='web',ios=platform==='ios';
assert.ok(web||ios||platform==='android');
assert.ok(['vite','rspack'].includes(bundler));
if(!web){
  assert.match(id,ios?/^[a-f\d-]{36}$/i:/^emulator-\d+$/);
  if(ios)assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
}
const out=resolve(destination),dir=resolve(build);
mkdirSync(out,{mode:0o700});
const load=name=>readFileSync(join(dir,name));
const result=JSON.parse(load('report.json'));
assert.equal(result.platform,platform);
assert.equal(result.mode,'production');
assert.equal(result.renderer,'document');
assert.equal(result.bundler,bundler);
assert.ok(result.modules.includes('spinon/local-web-view.mjs'));
for(const file of result.files)assert.equal(digest(load(file.name)),file.sha256);
const pkg=web?null:JSON.parse(load('preview.json'));
const host=web?await browser(load):mobile(platform,dir,pkg,id,socket);
const {PATH,HOME,USER,TMPDIR,IDB}=process.env;
const command=(bin,...args)=>execFileSync(bin,args,{env:{PATH,HOME,USER,TMPDIR},encoding:'utf8',
  timeout:30000,stdio:'pipe'}).trim();
const sim=(cmd,...args)=>command('xcrun',...simctl,cmd,id,...args);
const apple=(...args)=>command(IDB||'idb','--companion',socket,'ui',...args);
const report={platform,bundler,files:result.files,steps:[]};
const save=()=>writeFileSync(join(out,'run.json'),JSON.stringify(report,null,2)+'\n');
const processId=()=>ios?sim('spawn','launchctl','list').split('\n')
  .find(line=>line.includes('UIKitApplication:'+pkg.id+'['))?.split(/\s+/)[0]:
  host.android('pidof',pkg.id);
async function observe(name,step,input){
  let rows;
  for(let i=0;i<18;i++){
    await sleep(i?250:600);
    rows=host.observe('열람 '+step);
    if(rows.some(n=>n.label==='열람 '+step))break;
  }
  // 접근성 항목이 나타난 뒤 브라우저 자식의 비동기 그리기까지 기다린다.
  await sleep(1100);
  rows=host.observe('열람 '+step);
  const raw=web?host.evaluate("Array.from(document.querySelectorAll('iframe'),f=>({sandbox:f.getAttribute('sandbox'),title:f.title,src:f.getAttribute('src'),html:f.srcdoc}))"):undefined;
  const file=join(out,name+'.png');
  host.capture(file);
  report.steps.push({name,input,rows,raw,pid:web?undefined:processId(),png:digest(readFileSync(file))});
  save();
  console.log(platform,name,rows.map(x=>x.tag||x.role).join(','));
  assert.ok(rows.some(n=>n.label==='열람 '+step));
  const buttons=rows.filter(n=>n.label==='다음'&&(n.tag==='button'||n.role?.endsWith('Button')));
  assert.equal(buttons.length,1);
  return buttons[0].frame;
}
try{
  report.device=await host.start();
  if(!web)report.binary=digest(load(ios?'Spinon.app/Spinon':'Spinon.apk'));
  let next=await observe('first',0,null);
  for(const [i,name] of ['change','remove','restore'].entries()){
    const input=[Math.round(next.x+next.width/2),Math.round(next.y+next.height/2)];
    host.tap(...input.map(String));
    next=await observe(name,i+1,input);
    if(!web&&!i){
      if(ios)apple('button','HOME');
      else host.android('input','keyevent','3');
      await sleep(1200);
      const inactive=ios?!JSON.parse(apple('describe-all')).some(n=>n.role==='AXApplication'&&n.AXLabel==='스피논'):
        !host.android('dumpsys','activity','activities').split('\n')
          .some(line=>/mResumedActivity|topResumedActivity/.test(line)&&line.includes(pkg.id));
      report.inactive=inactive;
      save();
      assert.ok(inactive);
      if(ios)sim('launch',pkg.id);
      else host.android('am','start','-W','-n',pkg.id+'/dev.spinon.counter.SpinonActivity');
      next=await observe('resume',1,'resume');
    }
  }
  report.complete=true;
  save();
}finally{host.close();}
