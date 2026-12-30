// 호스트의 자체 집계와 별도로 서명할 때 사용한 파일 전체를 기기 저장소와 비교한다.
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { join } from 'node:path';
import { digest } from '../../packages/cli/src/graph-files.mjs';

async function source(root,id) {
  const path=join(root,id);
  const body=await readFile(join(path,'manifest.json'));
  const files=new Map([['graphs/'+digest(body),body]]);
  for(const {id:hash,sizeBytes} of JSON.parse(body).objects) {
    assert.match(hash,/^sha256:[0-9a-f]{64}$/);
    const name='objects/'+hash.slice(7);
    const bytes=await readFile(join(path,name));
    assert.equal(hash,'sha256:'+digest(bytes));
    assert.equal(sizeBytes,bytes.length);
    files.set(name,bytes);
  }
  return files;
}

function released(files,kept) {
  let graphs=0,objects=0,logical=0;
  for (const [name,bytes] of files) {
    if (kept.has(name)) continue;
    if (name.startsWith('graphs/')) graphs++;
    else objects++;
    logical+=bytes.length;
  }
  return `reclaimed graphs=${graphs} objects=${objects} logical=${logical}`;
}

export async function storeCheck(root) {
  const [a,b,c,d,e,f]=await Promise.all([...'ABCDEF'].map(id=>source(root,id)));
  const empty=released(new Map(),a);
  const be=new Map([...b,...e]);
  const retained=new Map([...a,...be]);
  const expected={
    prepare:[empty,empty,released(c,new Map([...a,...b])),released(d,retained)],
    restart:[released(be,a)],
  };
  return async (path,stage,output)=>{
    const removed=output.split(/\r?\n/).filter(line=>line.startsWith('reclaimed '));
    assert.deepEqual(removed,expected[stage]??[]);
    const files=stage==='prepare'?be:f;
    const names=[];
    for(const group of ['graphs','objects']) {
      for (const entry of await readdir(join(path,group),{withFileTypes:true})) {
        assert.ok(entry.isFile());
        names.push(group+'/'+entry.name);
      }
    }
    assert.deepEqual(names.sort(),[...files.keys()].sort());
    let bytes=0;
    for (const name of names) {
      const actual=await readFile(join(path,name));
      assert.ok(actual.equals(files.get(name)),name);
      bytes+=actual.length;
    }
    return {stage,versions:stage==='prepare'?['B','E']:['F'],files:names.length,bytes};
  };
}
