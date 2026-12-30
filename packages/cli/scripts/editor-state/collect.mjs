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
  async function capture(step) {
    let tree;
    for(let i=0;i<12;i++){
      await sleep(i?250:700);
      tree=host.observe('Focus',{focus:true});
      if(tree.some(r=>r.label?.startsWith('State')&&(step!=='leave'||r.label.length>8)))break;
    }
    const png=join(record,step+'.png');
    host.capture(png);
    const active=web?host.evaluate('document.activeElement.id || document.activeElement.localName'):undefined;
    save(step,{tree,active,png:digest(readFileSync(png)),snapshot:web?digest(readFileSync(png+'.txt')):undefined});
    const controls=tree.filter(r=>web?r.tag!=='div':r.label&&r.role!=='AXApplication');
    console.log(step,controls.map(r=>r.label).join('|'));
    // iOS에서 같은 커서를 다시 누르면 시스템 편집 메뉴가 입력란 뒤에 붙을 수 있다.
    if(platform==='ios'&&step==='same'&&controls.length>7){
      assert.deepEqual(controls.slice(7).map(r=>[r.role,r.label]),
        ['Select','Select All','AutoFill'].map(label=>['AXStaticText',label]));
    }else assert.equal(controls.length,7);
    return controls;
  }
  let controls=await capture('ready');
  for(const [step,index] of [['first',1],['same',1],['edit',-1],['second',2],['back',1],['leave',0]]){
    if(index===-1){
      if(web)host.insert('7');
      else if(platform==='android')host.android('input','text','7');
      else apple('text','7');
    }else{
      const {x,y,width,height}=controls[index].frame;
      host.tap(...[x+width*.86,y+height/2].map(n=>String(Math.round(n))));
    }
    controls=await capture(step);
  }
}finally{await host.close();}
