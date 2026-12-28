import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {verifyAllocation} from './verify-collection.mjs';

const root = new URL('../../spec/internal/evidence/s03-collection-allocation-2026-12-29/', import.meta.url);
const load = file => readFileSync(new URL(file,root),'utf8');

test('출력 공간을 미리 확보해 놓은 예비 실행은 할당 실패 근거에서 제외한다',()=>{
  assert.throws(()=>verifyAllocation(load('initial/ios-reserved.log')),assert.AssertionError);
});

for (const platform of ['android','ios']) {
  test(platform+' 회수 전후 두 세션의 기록을 확인한다',()=>{
    const input=load(platform+'-alloc.log');
    verifyAllocation(input);
    for(const [row,name,value] of [
      [1,'status','-4'],
      [1,'owner_tid','0'],
      [1,'document_collection_deferred','0'],
      [2,'document_collection_reclaimed_node_buffer_bytes','8'],
      [3,'document_collection_empty_handles','0'],
      [3,'document_nodes','1'],
      [4,'document_string_units','6'],
      [4,'document_collection_error','none'],
      [5,'document_collection_poisoned','1'],
      [8,'document_revision','20'],
      [12,'document_collection_scans','2'],
      [17,'document_collection_scanned_handles','1'],
      [18,'document_collection_deferred','9'],
      [19,'document_collection_wrapper_root_buffer_bytes','0'],
      [21,'document_collection_live_handles','1'],
    ]){
      const lines=input.trim().split('\n');
      const changed=lines[row].replace(new RegExp(' '+name+'=[^ ]+'),' '+name+'='+value);
      assert.notEqual(changed,lines[row]);
      lines[row]=changed;
      assert.throws(()=>verifyAllocation(lines.join('\n')),assert.AssertionError,name);
    }
  });
}
