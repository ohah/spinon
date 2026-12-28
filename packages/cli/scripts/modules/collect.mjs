import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';
import {simctl} from '../../src/common.mjs';

const [dir,bundler,platform,id,socket]=process.argv.slice(2);
assert.ok(dir&&['vite','rspack'].includes(bundler)&&['web','android','ios'].includes(platform));
if(platform==='android')assert.match(id,/^emulator-\d+$/);
if(platform==='ios'){
  assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
  assert.match(id,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
  assert.ok(!execFileSync('xcrun',[...simctl,'listapps',id],{stdio:'pipe',encoding:'utf8'}).includes('dev.spinon.preview.'));
}
const root=resolve(dir),app=join(root,'app'),generated=join(app,'generated'),out=join(root,'build');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
for(const name of ['App.jsx','types.mts','App.css','notes.cpp']){
  const path=name==='App.jsx'||name==='types.mts'?name:'../../examples/native/'+name;
  copyFileSync(new URL(path,import.meta.url),join(app,name));
}
copyFileSync(new URL('spinon.json',import.meta.url),join(app,'spinon.json'));
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const run=(...args)=>{
  let text;
  try{
    text=execFileSync(process.execPath,[cli,...args,'--project',app,'--json'],{encoding:'utf8',stdio:'pipe'});
  }catch(e){
    const err=JSON.parse(e.stdout).error;
    throw Error([err.code,err.message,err.details?.stage,err.details?.reason].filter(Boolean).join(' '));
  }
  return JSON.parse(text).data;
};
const bindings=run('bindings','--modules','--out',generated);
execFileSync('tsc',['--module','nodenext','--target','es2022','--strict','--noEmit',join(app,'types.mts')],
  {encoding:'utf8',stdio:'inherit'});
const result=run('build','--bindings',generated,'--platform',platform,'--out',out,'--bundler',bundler);
const load=name=>readFileSync(join(out,name));
for(const file of result.files)assert.equal(digest(load(file.name)),file.sha256);
const files={};
for(const name of ['App.jsx','types.mts','App.css','notes.cpp','spinon.json',...bindings.files.map(name=>'generated/'+name)]){
  files[name]=digest(readFileSync(join(app,name)));
}
assert.ok(load('app.js').includes(bindings.registrationId));
assert.ok(!load('app.js').includes('spinon_module::run'));
const host=platform==='web'?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
try{
  const device=await host.start();
  save('build',{device,platform,bundler,bindings,files:result.files,inputs:files});
  for(const [n,label] of ['대기',platform+' 73',platform+' 74'].entries()){
    let rows;
    for(let i=0;i<15;i++){
      await sleep(i?300:660);
      rows=host.observe('모듈 비교');
      if(rows.some(row=>row.label===label||row.label?.startsWith('실패 ')))break;
    }
    const png=join(root,n+'.png');
    host.capture(png);
    save(n,{rows,png:digest(readFileSync(png))});
    console.log(platform,n,rows.map(row=>row.label).filter(Boolean).join('|'));
    assert.ok(rows.some(row=>row.label===label));
    const button=rows.find(row=>row.label==='확인');
    assert.ok(button?.enabled);
    const {x,y,width,height}=button.frame;
    if(n<2)host.tap(...[x+width/2,y+height/2].map(v=>String(Math.round(v))));
  }
}finally{await host.close();}
