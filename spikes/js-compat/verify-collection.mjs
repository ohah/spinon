import assert from 'node:assert/strict';

const roots='Node_wrapper_root_buffer_메모리를_확보하지_못했습니다';
const result='HostDocument_회수_결과_buffer_메모리를_확보하지_못했습니다';

export function verifyAllocation(raw){
  const lines=raw.trim().split(/\r?\n/);
  assert.equal(lines.length,22);
  let owner,seq=0,deferred=0,revision=0,error='none',rootBytes=0,resultBytes=0;
  function row(name,count,nodes,live,empty){
    const [stage,n,...fields]=lines.shift().split(' ');
    assert.equal(stage,name);
    assert.equal(n,String(count));
    const r=Object.fromEntries(fields.map(v=>v.split('=')));
    assert.equal(Object.keys(r).length,fields.length);
    const number=k=>{
      assert.match(r[k],/^(0|[1-9]\d*)$/);
      const x=Number(r[k]);
      assert.ok(Number.isSafeInteger(x));
      return x;
    };
    const stat=k=>number('document_collection_'+k);
    assert.equal(r.op,'eval');
    assert.equal(r.status,'0');
    assert.equal(r.error,'none');
    assert.equal(r.cancel_requested,'false');
    assert.equal(number('seq'),++seq);
    owner??=number('owner_tid');
    assert.ok(owner>0&&number('caller_tid')!==owner);
    assert.equal(number('owner_tid'),owner);
    assert.equal(number('document_revision'),revision);
    assert.equal(number('render_tree_revision'),0);
    assert.equal(number('document_nodes'),nodes);
    assert.equal(number('document_string_units'),nodes*3);
    assert.equal(stat('scans'),seq);
    assert.equal(stat('deferred'),deferred);
    assert.equal(stat('poisoned'),0);
    assert.equal(r.document_collection_error,error);
    assert.equal(stat('live_handles'),live);
    assert.equal(stat('empty_handles'),empty);
    assert.equal(stat('scanned_handles'),live+empty);
    const a=stat('wrapper_root_buffer_bytes'),b=stat('reclaimed_node_buffer_bytes');
    assert.ok(a%4===0&&b%4===0);
    if(stage==='retryRoot'||stage==='fresh'){
      assert.ok(a>rootBytes&&a>=live*4);
    }else assert.equal(a,rootBytes);
    if(stage==='retryDrop'||stage==='fresh'){
      assert.ok(b>resultBytes&&b>=(live+empty)*4);
    }else assert.equal(b,resultBytes);
    rootBytes=a;
    resultBytes=b;
  }
  row('invalid',0,0,0,0);
  for(const n of [1,17,65]){
    revision+=n+(revision===0?1:0);
    deferred++;
    error=roots;
    row('root',n,n+1,n+1,0);
    deferred++;
    error=result;
    row('retryRoot',n,n+1,n+1,0);
    deferred++;
    row('drop',n,n+1,1,n);
    row('retryDrop',n,1,1,n);
    row('retained',n,1,1,0);
  }
  row('release',0,0,0,1);
  row('empty',0,0,0,0);

  // 새 세션은 이전의 진단 상태와 용량을 물려받지 않는다.
  owner=undefined;
  seq=deferred=revision=rootBytes=resultBytes=0;
  error='none';
  row('unused',0,0,0,0);
  revision++;
  row('fresh',1,1,1,0);
  row('end',0,0,0,1);
  row('closed',0,0,0,0);
}
