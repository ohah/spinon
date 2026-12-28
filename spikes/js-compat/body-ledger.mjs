import assert from 'node:assert/strict';

// 수거 시점에 기대지 않는 독립 비교 모델이다. 객체별 크기를 매번 다시 합산한다.
export function ledger(limit=Infinity,slots=Infinity) {
  const owners=new Map();
  let sequence=0;
  function used() {return [...owners.values()].reduce((n,row)=>n+row.size,0);}
  function resize(owner,id,size) {
    const old=owners.get(owner);
    assert.equal(id,old?.id??0);
    assert.ok(Number.isSafeInteger(size)&&size>=0);
    if (size+used()-(old?.size??0)>limit || (!old && size && owners.size===slots)) return;
    if (!size) {
      owners.delete(owner);
      return 0;
    }
    const result=id||++sequence;
    owners.set(owner,{id:result,size});
    return result;
  }
  return {resize,used,count:()=>owners.size};
}
