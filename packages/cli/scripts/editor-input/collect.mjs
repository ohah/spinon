// 실제 프로덕션 앱에서만 측정한다. 성공 순서를 모르는 이전 빌드도 같은 절차로 수집한다.
import {execFileSync} from 'node:child_process';
import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,readFileSync,rmdirSync,unlinkSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';
import {sources} from './source.mjs';

const [path,dest,framework,bundler,platform,id,socket]=process.argv.slice(2);
assert.ok(path&&dest&&['vite','rspack'].includes(bundler)&&['react','vue','svelte'].includes(framework));
assert.ok(['web','android','ios'].includes(platform));
const root=resolve(path),out=join(root,'out'),record=resolve(dest),web=platform==='web';
mkdirSync(root,{mode:0o700});
const save=(key,data)=>writeFileSync(join(record,key+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const {files,hashes}=sources(framework);
// 플랫폼별 앱은 같은 파일로 만들고 진입점은 프레임워크에 맞춘다.
const app=mkdtempSync(fileURLToPath(new URL('./project-',import.meta.url)));
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
let data;
try{
  for(const [name,bytes] of Object.entries(files))writeFileSync(join(app,name),bytes,{flag:'wx'});
  data=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--platform',platform,
    '--bundler',bundler,'--out',out,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
}finally{
  for(const name of Object.keys(files))unlinkSync(join(app,name));
  rmdirSync(app);
}
const load=name=>readFileSync(join(out,name));
for(const file of data.files){
  const bytes=load(file.name);
  assert.equal(digest(bytes),file.sha256);
  assert.equal(file.bytes,bytes.length);
}
mkdirSync(record,{mode:0o700});
const build={framework,bundler,platform,inputs:hashes,files:data.files};
if(!web){
  if(platform==='android'){
    const extract=entry=>digest(execFileSync('unzip',['-p',join(out,'Spinon.apk'),entry],{maxBuffer:80*1024*1024}));
    build.binary=extract('lib/arm64-v8a/*.so');
    build.dex=extract('classes*.dex');
  }else build.binary=digest(load('Spinon.app/Spinon'));
}
if(platform==='android')assert.match(id,/^emulator-\d+$/);
if(platform==='ios')assert.ok(process.env.SPINON_SIM_DEVICE_SET&&socket);
const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
try{
  save('build',{...build,device:await host.start()});
  for(let n=0;n<=6;n++){
    if(n){
      const key=String(n);
      if(web)host.insert(key);
      else if(platform==='android')host.android('input','text',key);
      else execFileSync(process.env.IDB||'idb',['--companion',socket,'ui','text',key],{timeout:30000});
    }
    let tree,status;
    for(let i=0;i<9;i++){
      await sleep(i?230:web?300:n===6?1200:630);
      tree=host.observe('Editor',{focus:true});
      status=tree.find(row=>row.label?.startsWith('Log '+n+' '))?.label;
      if(status)break;
    }
    const png=join(record,n+'.png');
    host.capture(png);
    const field=tree.find(row=>row.label==='Code');
    save(n,{tree,png:digest(readFileSync(png)),snapshot:web?digest(readFileSync(png+'.txt')):undefined});
    console.log(framework,bundler,platform,status,field?.value);
    assert.ok(status&&field,tree.map(row=>row.label).join('|'));
    if(n)continue;
    const {x,y,width,height}=field.frame;
    host.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
    await sleep(650);
  }
}finally{await host.close();}
