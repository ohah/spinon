import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync,readFileSync,writeFileSync,copyFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { browser,mobile } from './record-host.mjs';
import { digest } from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const root=resolve(dir);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,'--json'],
  {stdio:['ignore','pipe','inherit'],encoding:'utf8'})).data;
const app=join(root,'app');
run('create',app,'--framework','vue');
copyFileSync(new URL('./primitive-input.vue',import.meta.url),join(app,'App.vue'));
const read=name=>readFileSync(new URL('../../../'+name,import.meta.url),'utf8');
const groups=['encoding','url','abort'];
const source=groups.map(name=>read('spikes/js-compat/'+name+'.js')).join('\n;');
const reference=(name,engine='chrome')=>JSON.parse(
  read('spec/internal/evidence/j05-'+name+'-2026-12-27/'+engine+'.json'));
const chrome=groups.map(name=>reference(name));
const node=reference('url','node');
assert.deepEqual(chrome.map(a=>a.length),[131,58,26]);
const diff=chrome[1].flatMap((r,i)=>JSON.stringify(r)===JSON.stringify(node[i])?[]:[i]);
assert.deepEqual(diff,[9,16,36,37,39,40]);

for(const [platform,id] of [['web'],['android',android],['ios',ios]]){
  const web=platform==='web',out=join(root,platform);
  const expected=structuredClone(chrome);
  const secondary=web?[]:diff.slice(1);
  for(const index of secondary) expected[1][index]=node[index];
  const input=`export async function compare(){
    delete globalThis.abortCheck
    ;${source}
    for(let i=0;i<100 && globalThis.abortCheck===undefined;i++)
      await new Promise(resolve=>setTimeout(resolve,5))
    const expected=${JSON.stringify(expected)}
    const actual=[globalThis.encodingCheck,globalThis.urlCheck,globalThis.abortCheck]
    for(let g=0;g<actual.length;g++){
      const rows=JSON.parse(actual[g])
      if(rows.length!==expected[g].length) throw Error('행 '+g)
      for(let i=0;i<rows.length;i++)
        if(JSON.stringify(rows[i])!==JSON.stringify(expected[g][i])) throw Error(g+'행 '+i)
    }
  }`;
  writeFileSync(join(app,'compare.js'),input);
  const result=run('build','--bundler',bundler,'--platform',platform,'--project',app,'--out',out);
  const load=name=>readFileSync(join(out,name));
  for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  const map=JSON.parse(load('app.js.map'));
  assert.equal(map.sourcesContent[map.sources.indexOf('compare.js')],input);
  const save=(name,value)=>writeFileSync(join(root,platform+'-'+name+'.json'),JSON.stringify(value,null,2)+'\n');
  save('build',{platform,bundler,files:result.files,source:digest(source),
    compare:digest(input),counts:expected.map(rows=>rows.length),secondary});
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try{
    await host.start();
    let rows;
    const one=(name,kind)=>rows.find(r=>r.label===name && (r.tag===kind ||
        r.role?.endsWith(kind==='input'?'TextField':'Button') || (kind==='input' && r.role==='android.widget.EditText')));
    function point(item){
      assert.ok(item?.enabled);
      const {x,y,width,height}=item.frame;
      return [x+width/2,y+height/2].map(n=>String(Math.round(n)));
    }
    async function capture(stage,status){
      const typed=stage!=='initial';
      for(let i=0;i<20;i++){
        await sleep(250);
        rows=host.observe();
        if(rows.some(r=>r.label?.startsWith('실패 ')) ||
           (rows.some(r=>r.label===status) && rows.some(r=>r.label===(typed?'입력 73':'기록 없음')))) break;
      }
      save(stage,{platform,bundler,rows});
      host.capture(join(root,platform+'-'+stage+'.png'));
      assert.ok(rows.some(r=>r.label===status),rows.map(r=>r.label).join('|'));
      assert.equal(one('검사','button').enabled,typed);
      if(typed) assert.equal(one('번호','input').value,'73');
      console.log(platform,stage,status);
    }
    await capture('initial','준비');
    await host.type(...point(one('번호','input')));
    await capture('input','준비');
    for(const [stage,button,status] of [['first','검사','215건 통과 · 1'],['reject','잘못된 주소','기준 주소 거절'],['again','검사','215건 통과 · 2']]){
      host.tap(...point(one(button,'button')));
      await capture(stage,status);
    }
  }finally{host.close();}
}
