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
const steps=[];
try{
  const device=await host.start();
  delete device.app;
  const bundle=digest(load(web?'app.js':platform==='android'?'Spinon.apk':'Spinon.app/Spinon'));
  const save=()=>writeFileSync(join(root,'run.json'),
    JSON.stringify({platform,bundler,device,sources,bundle,steps},null,2)+'\n');
  for(let i=0;i<5;i++){
    await sleep(i?750:1700);
    const rows=host.observe(/^단계 /);
    steps.push(rows);
    save();
    host.capture(join(root,i+'.png'));
    console.log(i,rows.map(r=>[r.role??r.tag,r.label]));
    assert.equal(rows.filter(r=>r.label==='단계 '+Math.min(i,3)+' 호출 '+Number(i===4)).length,1);
    if(i===4)break;
    const label=i===3?'안내 보기':'다음';
    const targets=rows.filter(r=>r.label===label);
    assert.equal(targets.length,1);
    const [{enabled,frame:{x,y,width,height}}]=targets;
    assert(enabled&&width>0&&height>0);
    host.tap(Math.round(x+width/2),Math.round(y+height/2));
  }
}finally{
  host.close();
}
