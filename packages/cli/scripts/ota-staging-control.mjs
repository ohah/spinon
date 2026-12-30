// 기기 전용 저장소에서 같은 묶음을 세 번 시도한다. 앱이 멈춘 사이에만 자료를 준비한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readdirSync,readFileSync} from 'node:fs';
import {join} from 'node:path';
import {adb} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

export const wire=327680,staging=655360;

// B와 CSS만 바꾸는 F의 지연 모듈은 전체를 새로 쓰기에는 크지만 전송량 한도 안에 든다.
export function moduleBody(){
  const text=Array.from({length:65536},(_,i)=>'spinon-'+i.toString(16).padStart(4,'0')).join('');
  return 'globalThis.records='+JSON.stringify(text)+';';
}

export function stagingControl(path,packet,report){
  const objects=JSON.parse(readFileSync(join(path,'B','manifest.json'))).objects;
  const large=objects.filter(o=>o.sizeBytes>staging);
  assert.equal(large.length,1);
  const hash=large[0].id.slice(7);
  const raw=readFileSync(join(path,'B','objects',hash));
  assert.equal(digest(raw),hash);
  assert.equal(large[0].sizeBytes,raw.length);
  assert.ok(packet.length<=wire&&packet.length===report.wireBytes);
  assert.ok(report.fetchedBytes>=raw.length&&report.fetchedBytes-raw.length<staging);
  const wrong=Buffer.from(raw);
  wrong[0]^=1;
  return {raw,wrong,proof:{staging,wire,hash,bytes:raw.length,damaged:digest(wrong),
    packet:digest(packet),report,attempts:[]}};
}

export function storageCheck({control,apple,directory,app,id,put,packet}){
  const {raw,wrong,proof}=control;
  function list(folder){
    const dir=join(directory,folder);
    if(apple)return readdirSync(dir).sort();
    const names=execFileSync(adb,['-s',id,'shell','run-as',app,'ls','-1A',dir],{encoding:'utf8'}).trim();
    return names?names.split(/\r?\n/).sort():[];
  }
  function inspect(file){
    const name=join(directory,file);
    const data=apple?readFileSync(name):
      execFileSync(adb,['-s',id,'exec-out','run-as',app,'cat',name],{maxBuffer:4*1024*1024});
    return {bytes:data.length,hash:digest(data)};
  }
  function inventory(){
    const examine=kind=>{
      const dir='spinon-ota/'+kind;
      return Object.fromEntries(list(dir).map(name=>{
        assert.match(name,/^[a-f0-9]{64}$/);
        return [name,inspect(dir+'/'+name)];
      }));
    };
    return {graphs:examine('graphs'),objects:examine('objects')};
  }
  const update='spinon-update.spu';
  return {
    prepare(step){
      if(step!=='empty')put('spinon-ota/objects/'+proof.hash,step==='damaged'?wrong:raw);
      const before=inventory();
      put(update,packet);
      const input=inspect(update);
      assert.deepEqual(input,{bytes:packet.length,hash:proof.packet});
      proof.attempts.push({step,before,input});
    },
    finish(){
      const attempt=proof.attempts.at(-1);
      attempt.removed=!list('.').includes(update);
      assert.equal(attempt.removed,true);
      attempt.after=inventory();
      if(attempt.step!=='signed')assert.deepEqual(attempt.after,attempt.before);
    },
  };
}
