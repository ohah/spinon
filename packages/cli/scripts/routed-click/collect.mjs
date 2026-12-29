// 실제 프로덕션 앱에서만 측정한다. 성공 순서를 모르는 이전 빌드도 같은 절차로 수집한다.
import {execFileSync} from 'node:child_process';
import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,readFileSync,rmdirSync,unlinkSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';
import {sources,runtime} from './source.mjs';
import {targets} from './expected.mjs';

const [path,dest,framework,bundler,platform,id,socket]=process.argv.slice(2);
assert.ok(path&&dest&&['vite','rspack'].includes(bundler)&&['react','vue','svelte'].includes(framework));
assert.ok(['web','android','ios'].includes(platform));
const root=resolve(path),out=join(root,'out'),record=resolve(dest),web=platform==='web';
mkdirSync(root,{mode:0o700});
const save=(key,data)=>writeFileSync(join(record,key+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const {files,hashes}=sources(framework);
// React 프로젝트에서도 워크스페이스의 라우터 하위 모듈을 찾을 수 있도록 한다.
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
  build.runtime=runtime(framework);
  build.binary=digest(platform==='ios'?load('Spinon.app/Spinon'):
    execFileSync('unzip',['-p',join(out,'Spinon.apk'),'classes*.dex'],{maxBuffer:32*1024*1024}));
}
const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
try{
  save('build',{...build,device:await host.start()});
  for(let n=0;n<=targets.length;n++){
    let tree;
    for(let i=0;i<10;i++){
      await sleep(i?300:550);
      tree=host.observe('Routing');
      if(tree.some(row=>row.label?.startsWith('Log '+n+' ')))break;
    }
    const png=join(record,n+'.png');
    host.capture(png);
    save(n,{tree,png:digest(readFileSync(png)),snapshot:web?digest(readFileSync(png+'.txt')):undefined});
    const status=tree.find(row=>row.label?.startsWith('Log '+n+' '))?.label;
    assert.ok(status,tree.map(row=>row.label).join('|'));
    console.log(framework,bundler,platform,status);
    if(n===targets.length)break;
    const {x,y,width,height}=tree.find(row=>row.label===targets[n]&&row.enabled).frame;
    host.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
  }
}finally{await host.close();}
