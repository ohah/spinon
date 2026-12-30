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
  const apple=(...args)=>execFileSync(process.env.IDB||'idb',['--companion',socket,'ui',...args],{timeout:30000});
  const capture=async (name,count)=>{
    let tree,field;
    for(let i=0;i<12;i++){
      await sleep(i?300:count<2?2600:650);
      tree=host.observe('Direction',{focus:true});
      field=tree.find(row=>row.label==='Code');
      if(field&&tree.some(row=>row.label?.startsWith('State '+count+' ')))break;
    }
    const png=join(record,name+'.png');
    host.capture(png);
    const selection=web?host.evaluate('(()=>{const e=document.querySelector("input");return [e.selectionStart,e.selectionEnd,e.selectionDirection,document.activeElement===e]})()'):undefined;
    save(name,{tree,selection,png:digest(readFileSync(png)),snapshot:web?digest(readFileSync(png+'.txt')):undefined});
    console.log(name,field?.value,tree.filter(r=>/^(Request|Later|Events|State) /.test(r.label)).map(r=>r.label).join('|'));
    assert.ok(field&&tree.some(row=>row.label?.startsWith('State '+count+' ')));
    return field;
  };
  const {x,y,width,height}=(await capture('blurred',0)).frame;
  host.tap(...[x+width*.94,y+height/2].map(n=>String(Math.round(n))));
  await sleep(720);
  for(const key of ['0','7']){
    if(web)host.insert(key);
    else if(platform==='android')host.android('input','text',key);
    else apple('text',key);
    await capture(key==='0'?'focused':'replace',key==='0'?1:2);
  }
}finally{await host.close();}
