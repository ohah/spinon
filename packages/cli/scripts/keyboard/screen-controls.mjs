import assert from 'node:assert/strict';
import {cpSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {verifyScreen} from './screen.mjs';
import {digest} from '../../src/graph-files.mjs';

const base=resolve(process.argv[2]);
const copy=mkdtempSync(join(tmpdir(),'spinon-keyboard-'));
const field=join(copy,'field','1.json');
const folder=join(copy,'after','vite');
const manifest=join(folder,'record.json');
let rejected=0;
function run(fail,probe=false){
  if(!probe){
    if(!fail)return verifyScreen(copy,base);
    assert.throws(()=>verifyScreen(copy,base),{code:'ERR_ASSERTION'});
    rejected++;
    return;
  }
  const path=fileURLToPath(new URL('verify.mjs',import.meta.url));
  const result=spawnSync(process.execPath,[path,'--field',copy],{encoding:'utf8'});
  if(fail){
    assert.equal(result.status,1);
    assert.match(result.stderr,/ERR_ASSERTION/);
    rejected++;
  }else assert.equal(result.status,0,result.stderr);
}
const encode=data=>JSON.stringify(data,null,2)+'\n';
function change(file,edit,check){
  const before=readFileSync(file);
  const data=JSON.parse(before);
  edit(data);
  try{
    writeFileSync(file,encode(data));
    check();
  }finally{writeFileSync(file,before);}
}
function record(edit){change(manifest,edit,()=>run(true));}
function stage(name,edit){
  const file=join(folder,name+'.json');
  // 행을 고친 뒤 해시도 다시 계산해, 내용이 어긋난 사실 자체를 찾아야 한다.
  change(file,edit,()=>record(data=>{
    data.steps.find(s=>s.name===name).json=digest(readFileSync(file));
  }));
}
const action=rows=>rows.find(r=>r.AXLabel==='완료');
try{
  cpSync(base,copy,{recursive:true});
  run(false);
  run(false,true);
  record(d=>d.version='before');
  record(d=>d.host='a'.repeat(64));
  record(d=>d.binary=JSON.parse(readFileSync(join(copy,'before','vite','record.json'))).binary);
  record(d=>d.files[0].bytes++);
  record(d=>d.steps.reverse());
  record(d=>d.steps.splice(2,1));
  record(d=>d.steps[0].png=d.steps[1].png);
  record(d=>d.steps[1].json=d.steps[2].json);
  stage('seven',rows=>rows[2].AXValue='73');
  stage('1',rows=>rows[4].AXLabel='0 default 73');
  stage('1',rows=>action(rows).AXLabel='이동');
  stage('1',rows=>action(rows).frame.y=10);
  stage('reopen',rows=>action(rows).enabled=false);
  stage('dismiss',rows=>rows.push(rows[3]));
  stage('2',rows=>rows[2].AXValue='73');
  stage('3',rows=>rows.find(r=>r.AXLabel==='다음').AXLabel='전송');
  stage('7',rows=>rows.find(r=>r.AXLabel==='.').AXLabel='!');
  stage('8',rows=>rows.find(r=>r.AXLabel==='@').enabled=false);
  stage('9',rows=>rows[3].enabled=true);
  change(field,data=>data.input.label='Code 10 9',()=>run(true,true));
  run(false);
  run(false,true);
  console.log('입력기 기록 변형',rejected+'건 거부, 복원 후 재검사 통과');
}finally{rmSync(copy,{recursive:true,force:true});}
