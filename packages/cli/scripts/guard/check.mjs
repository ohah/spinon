import assert from 'node:assert/strict';
import {originalCli,originalHash} from './terminal/archive.mjs';
import {execFileSync} from 'node:child_process';
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../../src/graph-files.mjs';

const [path,mode,source]=process.argv.slice(2);
assert.ok(path&&(mode==='--verify'||mode==='--record'&&source));
const root=resolve(path);
const input=name=>new URL(name,import.meta.url);
const files=['project.mjs','web.sh','../gesture/App.jsx','../gesture/App.css','../gesture/spinon.json',
  '../gesture/web.mjs','../../../platform/src/touch.mjs'];
const pin=Object.fromEntries(files.map(name=>[name,digest(readFileSync(input(name)))]));
// 기본 등록이 없던 시절의 입력 생성기다. 앱과 출력물은 아래에서 브라우저 설정으로 다시 빌드한다.
const historic=resolve(dirname(process.argv[1]),'../../../../spec/internal/evidence/s08-web-touch-2026-12-28');
const archived=mode==='--verify'&&root===historic;
if(archived){
  pin['project.mjs']='de42a37ffe2354e6edf3d5da5d7f98922504b36ab8f52266b83997fb2b1624c9';
  pin['../../../platform/src/touch.mjs']=originalHash;
}
if(mode==='--record'){
  mkdirSync(root,{mode:0o700});
  writeFileSync(join(root,'inputs.json'),JSON.stringify(pin,null,2)+'\n');
}
assert.deepEqual(JSON.parse(readFileSync(join(root,'inputs.json'))),pin);
const cli=fileURLToPath(input('../../src/main.mjs'));
const project=fileURLToPath(input('project.mjs'));
const rows=['pan','two','first','during','ready','fresh','removed'];
for(const name of ['vite','rspack'])for(const state of ['on','off']){
  const key=name+'-'+state;
  const out=join(root,key);
  if(mode==='--record'){
    mkdirSync(out);
    for(const file of ['web.json',...rows.map(key=>key+'.png')])
      copyFileSync(join(source,'guard-'+key,'result',file),join(out,file));
  }
  const saved=JSON.parse(readFileSync(join(out,'web.json')));
  assert.equal(saved.product,'Chrome/159.0.8154.113');
  assert.equal(saved.bundler,name);
  const temp=mkdtempSync(join(tmpdir(),'spinon-touch-'));
  try{
    const app=join(temp,'app'),build=join(temp,'web');
    execFileSync(process.execPath,[project,app,state]);
    const {data}=JSON.parse(execFileSync(process.execPath,[archived?originalCli(temp):cli,'build','--project',app,'--platform','web',
      '--bundler',name,'--out',build,'--json']));
    assert.deepEqual(data.files,saved.files);
    for(const file of data.files)assert.equal(digest(readFileSync(join(build,file.name))),file.sha256);
    const map=JSON.parse(readFileSync(join(build,'app.js.map')));
    const index=map.sources.indexOf('spinon/touch.mjs');
    assert.ok(index>=0);
    assert.equal(digest(map.sourcesContent[index]),pin['../../../platform/src/touch.mjs']);
  }finally{rmSync(temp,{recursive:true,force:true});}

  const protectedTap=state==='on';
  assert.deepEqual(saved.records.map(s=>s.action),rows);
  const regular=['touchstart','touchend','click','result'];
  for(const [i,{action,events,lines}] of saved.records.entries()){
    const mid=i>=3&&!protectedTap?1:0;
    assert.equal(lines[0],'터치 확인');
    assert.equal(lines[1],'호출 '+Number(i>=2)+' '+mid+' '+Number(i>=5));
    assert.equal(lines[3],i<2?'처음':i<4?'교체':'최종');
    if(i>3)assert.equal(lines[2],'대상 81');
    assert.deepEqual(events.map(e=>e[0]),[
      ['touchstart','touchmove','touchcancel'],['touchstart','touchstart','touchend','touchend'],
      regular,protectedTap?['touchstart','result']:['touchstart','click','result'],[],regular,regular][i]);
    assert.ok(events.every(e=>e[1]===true));
    if(i===1)assert.deepEqual(events.map(e=>e[2]),[1,2,1,0]);
    if(i>1&&i!==4){
      const [kind,trusted,id,same,prevented]=events.at(-1);
      assert.equal(kind,'result');
      assert.ok(trusted&&Number.isInteger(id)&&id>0);
      assert.equal(same,i!==3);
      assert.equal(prevented,i===3&&protectedTap);
    }
    assert.equal(readFileSync(join(out,action+'.png')).subarray(0,8).toString('hex'),'89504e470d0a1a0a');
  }
  console.log(name,state,'Chrome 터치 7단계와 빌드 일치');
}
