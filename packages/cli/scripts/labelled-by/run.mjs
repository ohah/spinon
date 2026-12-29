import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';
import {picture} from '../png/input.mjs';

const [path,bundler,platform,id,socket]=process.argv.slice(2);
assert.ok(path&&['vite','rspack'].includes(bundler)&&['web','android','ios'].includes(platform));
if(platform==='android')assert.match(id,/^emulator-\d+$/);
if(platform==='ios')assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
const web=platform==='web',root=resolve(path),project=join(root,'project'),out=join(root,'build');
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
mkdirSync(root,{mode:0o700});
mkdirSync(project);
const sources={};
for(const [name,bytes] of [
  ['App.jsx',readFileSync(new URL('App.jsx',import.meta.url))],
  ['App.css',readFileSync(new URL('App.css',import.meta.url))],
  ['image.png',picture(60,40,[27,78,168])],
  ['spinon.json',Buffer.from(JSON.stringify({schemaVersion:1,entry:'App.jsx',renderer:'document'}))],
]){
  writeFileSync(join(project,name),bytes);
  sources[name]=digest(bytes);
}
execFileSync(process.execPath,[cli,'build','--platform',platform,'--bundler',bundler,
  '--project',project,'--out',out,'--json'],{stdio:['ignore','pipe','inherit']});
const load=name=>readFileSync(join(out,name));
const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
const steps=[],frames=[];
let emptyAtLaunch=0;
const tracked=['packages/renderer/src/document.mjs','crates/spinon-ffi/src/runtime_gpu/ffi/controls.rs',
  'crates/spinon-ffi/src/runtime_gpu/ffi/controls/names.rs','crates/spinon-ffi/src/runtime_gpu/ffi/controls/list.rs',
  'crates/spinon-ffi/src/runtime_gpu/ffi/controls/references.rs',
  'packages/cli/scripts/record-host.mjs','packages/cli/scripts/labelled-by/run.mjs'];
const inputs=Object.fromEntries(tracked.map(key=>[key,digest(readFileSync(new URL('../../../../'+key,import.meta.url)))]));
try{
  const device=await host.start();
  delete device.app;
  const bundle=digest(load(web?'app.js':platform==='android'?'Spinon.apk':'Spinon.app/Spinon'));
  const save=()=>writeFileSync(join(root,'run.json'),
    JSON.stringify({platform,bundler,device,sources,bundle,inputs,emptyAtLaunch,steps,frames},null,2)+'\n');
  for(let i=0;i<7;i++){
    await sleep(i?850:1800);
    let rows=host.observe(/^단계 /);
    // 시뮬레이터의 첫 앱과 상태 문단이 조회될 때까지만 기다린다. 이름 불일치는 다시 읽지 않는다.
    while(platform==='ios'&&i===0&&rows.length===0&&emptyAtLaunch<5){
      emptyAtLaunch++;
      await sleep(400);
      rows=host.observe(/^단계 /);
    }
    steps.push(rows);
    const png=join(root,i+'.png');
    host.capture(png);
    frames.push({png:digest(readFileSync(png)),...(web?{tree:digest(readFileSync(png+'.txt'))}:{})});
    save();
    const wanted='단계 '+Math.min(i,4)+' 버튼 '+Number(i>=5)+' 링크 '+Number(i===6);
    console.log(i,rows.map(r=>[r.role??r.tag,r.label,r.rowAtCenter?.label]));
    assert.equal(rows.filter(r=>r.label===wanted).length,1);
    if(i===6)break;
    const target=i<4?rows.filter(r=>r.label==='다음'):
      rows.filter(r=>web?r.tag===(i===4?'button':'a')&&r.label!=='다음':
        i===4?['AXButton','android.widget.Button'].includes(r.role)&&r.label!=='다음':
          r.role==='AXLink'||(r.role==='android.widget.TextView'&&r.label!==wanted&&r.frame.y<rows.find(r=>r.role==='android.widget.ImageView').frame.y));
    assert.equal(target.length,1);
    const [{enabled,frame:{x,y,width,height}}]=target;
    assert(enabled&&width>0&&height>0);
    host.tap(Math.round(x+width/2),Math.round(y+height/2));
  }
}finally{
  host.close();
}
