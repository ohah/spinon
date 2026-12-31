// Chrome에서 수집한 이름과 그 순서를 고정하고 각 이벤트의 관찰값을 따로 계산한다.
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {verifyListenerLog} from '../../../../spikes/js-compat/verify-listeners.mjs';

const inventories=[
  [103,'c81b4b60940af00f8057f2faa4ec3afff0bc380bf26024bae809c9747839e028'],
  [118,'c69f9386b7bae2c18b4db977f11bbb2ce047d9d06b62c0064a8a37d353fe43b5'],
  [100,'007e5152cd72e23af779010973e91281e410e692fbbd572bb3a083d9a91c1649'],
];
const legacy=['webkitAnimationStart','webkitAnimationIteration','webkitAnimationEnd','webkitTransitionEnd'];

export function handlers(data){
  const fields=[],receivers=[],values=[];
  for(const [i,[size,hash]] of inventories.entries()){
    const keys=data.fields.filter(row=>row[0]===i).map(row=>row[1]);
    assert.equal(keys.length,size);
    assert.equal(createHash('sha256').update(JSON.stringify(keys)).digest('hex'),hash);
    for(const key of keys){
      const name=key.slice(2);
      const type=legacy.find(s=>s.toLowerCase()===name)??name;
      const accessors=i===2&&key==='onerror'?null:['get '+key,'set '+key];
      const passive=i!==0&&['wheel','mousewheel'].includes(name);
      fields.push([i,key,true,true,true,0,1,accessors,true,type===name?null:true,passive,!passive,true,
        [[true,true,true,type,2,1,false]]]);
    }
    for(let j=0;j<7;j++){
      const valid=j===i+4||(i===2&&j<2);
      receivers.push(valid?[i,true,true]:[i,'TypeError','TypeError']);
    }
    // 객체 세 개, null, 나머지 원시 값 여섯 개와 인수가 없는 setter 호출이다.
    for(let j=0;j<10;j++)values.push([i,j>=3,j<=3,[]]);
    values.push([i,true,true]);
  }
  assert.deepEqual(data.fields,fields);
  assert.deepEqual(data.receivers,receivers);
  assert.deepEqual(data.values,values);

  const cancelled=[false,true,false,true,0],normal=[true,false,true,true,0];
  const same=['같음',true,true,false],end=['끝',false];
  assert.deepEqual(data.order,[
    '캡처',same,same,['끝',true],cancelled,'캡처','교체',end,normal,
    '캡처',end,'다시',normal,'캡처',end,'객체 뒤','마지막',normal,
  ]);
  const returns=Array.from({length:8},(_,i)=>[i===1?cancelled:normal,normal]);
  assert.deepEqual(data.cancelled,[...returns,[false,true]]);
  assert.deepEqual(data.nested,['바깥','안쪽','뒤','뒤']);
  assert.deepEqual(data.changes,[
    ['replace',['앞','새','뒤','/','새','뒤']],['remove',['앞','뒤','/','뒤']],
    ['again',['앞','뒤','/','뒤','새']],['capture',['앞','뒤','새','/','뒤','새']],
    ['add',['앞','뒤','/','뒤','새']],['stop',['앞','/','새','뒤']],
    ['문서',[['캡처',false],'처리기',['일반',true]],cancelled],
    ['전역',['처리기',['일반',true],['캡처',true]],cancelled],
  ]);
  assert.deepEqual(data.clicks,[[true,'click',false,2],[true,true,true,3],[true,true,false,3]]);
}

export function checkBinaries(rows,sha256){
  const files=['ios-session','ios-gc','android-session','android-gc'];
  assert.deepEqual(rows.map(r=>r.file),files);
  assert.equal(new Set(files.map(f=>sha256[f])).size,4);
  for(const {file,bytes,tableBytes,strings,symbols} of rows){
    assert.ok(Object.hasOwn(sha256,file));
    for(const size of [bytes,tableBytes])assert.ok(Number.isSafeInteger(size)&&size>0);
    const enabled=file.endsWith('-gc');
    assert.deepEqual(strings,{
      requestLifecycleCollectionForTesting:enabled,'cycles=24 connected=24 peer=24':enabled,
      '--listeners':enabled,'handler_cycles=24':enabled,
    });
    assert.deepEqual(symbols,{RequestLifecycleCollectionForTesting:enabled,CheckListeners:enabled});
  }
}

export function listenerRun(platform,run){
  verifyListenerLog(run.stdout,true);
  return {argv:[platform+'-gc','--listeners'],exit:0,stdout:run.stdout};
}
