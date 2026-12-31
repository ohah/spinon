import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';

const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const result={applied:false,targets:1,graphs:0,objects:2,logicalBytes:11};

// 실제 CLI의 자식 프로세스에서만 복사 시점을 고정한다. 원본이 없을 때의 오류는 OS가 반환한다.
const hook=`
const fs=require('node:fs');
const {PROGRAM,TRACK,MODE,GAPS}=process.env;
const create=fs.mkdtempSync,copy=fs.copyFileSync;
let attempt=0;
fs.mkdtempSync=function(prefix,...args){
  if(prefix.endsWith('spinon-publisher-')){
    fs.appendFileSync(TRACK,'d');
    if(MODE==='folder')throw Object.assign(new Error(PROGRAM),{code:'ENOENT'});
  }
  return create(prefix,...args);
};
fs.copyFileSync=function(src,dest,flags){
  if(src!==PROGRAM)return copy(src,dest,flags);
  fs.appendFileSync(TRACK,'c');
  if(['EACCES','ENOSPC','EDQUOT'].includes(MODE))throw Object.assign(new Error(src),{code:MODE});
  if(MODE==='occupied')fs.writeFileSync(dest,'이미 있음',{flag:'wx'});
  if(++attempt>Number(GAPS))return copy(src,dest,flags);
  fs.renameSync(src,src+'.next');
  try{return copy(src,dest,flags);}
  catch(error){
    if(error.code==='ENOENT')fs.appendFileSync(TRACK,'m');
    throw error;
  }finally{fs.renameSync(src+'.next',src);}
};
require('node:module').syncBuiltinESMExports();
`;

for(const [mode,gaps,copies,reason] of [
  ['normal',0,1,null],['first',1,2,null],['four',4,5,null],['missing',5,5,'Prepare'],
  ['folder',0,0,'Prepare'],['occupied',0,1,'Prepare'],['EACCES',0,1,'Prepare'],
  ['ENOSPC',0,1,'Prepare'],['EDQUOT',0,1,'Prepare'],['empty',1,2,'EmptyReport'],
]){
  test('발행기 준비 중 복사와 명령 실행 횟수 · '+mode,t=>{
    const root=mkdtempSync(join(tmpdir(),'spinon-copy-'));
    t.after(()=>rmSync(root,{recursive:true,force:true}));
    const scratch=mkdtempSync(join(root,'tmp-'));
    const track=join(root,'calls'),program=join(root,'비공개'),preload=join(root,'hook.cjs');
    const artifact={reason:'compiler-artifact',target:{name:'spinon-publish',kind:['bin']},executable:program};
    writeFileSync(preload,hook);
    writeFileSync(join(root,'cargo'),'#!/bin/sh\nprintf b >>"$TRACK"\nprintf %s "$REPORT"\n',{mode:0o700});
    const body='#!/bin/sh\nprintf x >>"$TRACK"\n'+(mode==='empty'?'':"printf %s '"+JSON.stringify({ok:true,data:result})+"'\n");
    writeFileSync(program,body,{mode:0o700});
    const env={...process.env,PATH:root,TMPDIR:scratch,TMP:scratch,TEMP:scratch,
      PROGRAM:program,TRACK:track,MODE:mode,GAPS:String(gaps),REPORT:JSON.stringify(artifact)};
    const response=spawnSync(process.execPath,['--require',preload,cli,'gc-local','--store',root,
      '--targets',join(root,'목록'),'--json'],{env,encoding:'utf8',timeout:10000});
    assert.ifError(response.error);
    assert.equal(response.stderr,'');
    assert(!response.stdout.includes(root)&&!response.stdout.includes('비공개'));
    assert.deepEqual(readdirSync(scratch),[]);
    assert.equal(readFileSync(program,'utf8'),body);
    assert(!existsSync(program+'.next'));
    const steps=readFileSync(track,'utf8');
    t.diagnostic(JSON.stringify({mode,steps,status:response.status}));
    assert.equal(steps,'bd'+'cm'.repeat(gaps)+'c'.repeat(copies-gaps)+(reason==='Prepare'?'':'x'));
    const packet=JSON.parse(response.stdout);
    assert.equal(response.status,reason?4:0);
    if(reason){
      assert.equal(packet.error.code,'TOOLCHAIN');
      if(['ENOSPC','EDQUOT'].includes(mode))assert.match(packet.error.message,/임시 저장 공간/);
      else assert.doesNotMatch(packet.error.message,/임시 저장 공간/);
      assert.deepEqual(packet.error.details,reason==='Prepare'?{reason}:{reason,exitCode:0});
    }else assert.deepEqual(packet.data,result);
  });
}
