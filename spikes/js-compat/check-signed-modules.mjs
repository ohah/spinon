import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { cycleObjects } from './module-cycle.mjs';

const root=process.argv[2];
assert.ok(root,'웹·모바일·폴더·스트림 원본을 저장한 폴더를 지정하세요.');
const read=name=>readFileSync(join(root,name+'.txt'),'utf8').trim().split(/\r?\n/);
const web=read('web'), mobile=read('mobile');
const hashes=rows=>rows.filter(s=>/^(cycle|sha256)=[{]/.test(s));
assert.equal(hashes(web).length,5);
assert.deepEqual(hashes(web),hashes(mobile));
const cycle='cycle='+JSON.stringify(cycleObjects);
assert.ok(web.includes(cycle));
const trace=[true,'한글',true,42,'shared,main,lazy'];
assert.ok(web.includes('chrome='+JSON.stringify(['shared,main',trace,trace,true,true,1,true,'lazy-failed'])));
const flags='cycle=ok meta=ok cache=ok errors=ok origin=ok';
assert.equal(mobile.filter(row=>row===flags+' immutable=ok').length,2);

const platforms=['ios','android'];
const tools=['vite','rspack'];
for (const input of ['folder','stream']) {
  const rows=read(input);
  const starts=rows.flatMap((line,index)=>line.startsWith('react={')?[index]:[]);
  assert.equal(starts.length,4);
  const seen=new Set();
  for (const [index,start] of starts.entries()) {
    const block=rows.slice(start,starts[index+1]);
    const {tool,platform,id,chunks}=JSON.parse(block[0].slice(6));
    assert.ok(tools.includes(tool) && platforms.includes(platform) && chunks>=2);
    seen.add(tool+'-'+platform);
    assert.equal(block[1],cycle);
    assert.equal(block.filter(line=>line==='react=B->B+ lazy=ok').length,4);
    const signed=block.flatMap((line,i)=>line==='signed-'+flags?[block[i+1]]:[]);
    assert.deepEqual(signed,[10,11].map(i=>'platform='+platform+' attempt='+i+' document=F'));
    assert.ok(block.includes('signature=ok exception=ok timeout=ok replay=ok exit=unconfirmed'));
    assert.ok(block.includes('online=ok reports=4 retried=1 remaining=0'));
    assert.ok(block.includes('damaged=protected builtin-only=ok'));
    const ack=JSON.parse(block.find(line=>line.startsWith('ack=')).slice(4));
    assert.deepEqual(ack.map(r=>[r.snapshotId,r.reason,r.fallback]),[
      ['C','javascript',id],['D','timeout',id],['E','interrupted',id],[id,'unhealthy','A']
    ]);
    if (input==='stream') assert.ok(block.includes('requests=["cut","forged","B","B","C","C","D","E","F","F"]'));
  }
  assert.equal(seen.size,4);
}
console.log('J13 · 5개 순환 예제 모듈의 해시와 8개 조합의 서명 그래프 실행 16회 일치');
