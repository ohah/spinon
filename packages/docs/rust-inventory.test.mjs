import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { inventoryTable, lockHash, selectedPackages } from './rust-inventory.mjs';

const folder='/workspace (copy)';
const ffi={name:'spinon-ffi',version:'0.1.0',manifest_path:folder+'/crates/spinon-ffi/Cargo.toml',source:null,license:null};
const dep={name:'jni-sys',version:'0.4.1',source:'registry+https://github.com/rust-lang/crates.io-index',license:'MIT OR Apache-2.0'};
const root='spinon-ffi v0.1.0 ('+folder+'/crates/spinon-ffi)\t\t.';
const line='jni-sys v0.4.1\tMIT OR Apache-2.0\t.';

test('선택한 버전만 표시하고 같은 의존성의 여러 경로는 한 번만 센다',()=>{
  const tree=[root,line,line+' (*)',line.replace('0.4.1','0.3.1')].join('\r\n');
  const entries=selectedPackages(folder,[ffi,dep,{...dep,version:'0.3.1'},{...dep,name:'unused'}],tree);
  assert.deepEqual([...entries.keys()],['spinon-ffi v0.1.0','jni-sys v0.4.1','jni-sys v0.3.1']);
  const other=selectedPackages(folder,[ffi],root);
  const table=inventoryTable([entries,entries,other,other]);
  assert.doesNotMatch(table,/workspace|unused|Cargo.toml/);
  assert.ok(table.includes('| `jni-sys` | 0.4.1 | crates.io | `MIT OR Apache-2.0` | 포함 | 포함 | — | — |'));
  assert.ok(table.includes('| 합계 | 3종 | | | 3 | 3 | 1 | 1 |'));
  assert.throws(()=>inventoryTable([entries,other]));
  const changed=new Map(entries);
  changed.set('jni-sys v0.4.1',{source:'vendor',license:dep.license});
  assert.throws(()=>inventoryTable([entries,changed,other,other]));
});

test('패키지와 경로, 선언 원문과 트리 문법이 모두 맞아야 한다',()=>{
  const tree=root+'\n'+line;
  for (const [packages,text] of [
    [[ffi,dep],''], [[ffi,dep],line], [[ffi],tree], [[ffi,dep,dep],tree],
    [[ffi,dep],tree.replace('workspace','other')],
    [[ffi,dep],tree.replace(' OR ',' AND ')],
    [[ffi,dep],tree+'\n알 수 없는 자료'],
    [[ffi,{...dep,source:'git+unexpected'}],tree],
    [[ffi,{...dep,license:null}],tree.replace(dep.license,'')],
    [[ffi,{...dep,license:'<b>'}],tree.replace(dep.license,'<b>')],
  ]) assert.throws(()=>selectedPackages(folder,packages,text));
});

test('현재 목록에서 두 대상과 OTA 차이, 선언이 없는 자체 패키지를 구분한다',()=>{
  const page=readFileSync(new URL('../../spec/internal/0160-mobile-rust.md',import.meta.url),'utf8');
  assert.ok(page.includes(lockHash()));
  const rows=page.split('\n').filter(s=>s.startsWith('| `')).map(s=>s.split('|').slice(1,-1).map(x=>x.trim()));
  assert.equal(rows.length,202);
  assert.equal(new Set(rows.map(([name,version])=>name+' '+version)).size,202);
  assert.ok(rows.every(r=>r.length===8 && (r[2]==='스피논')===(r[3]==='미정')));
  assert.equal(rows.filter(r=>r[3]==='미정').length,13);
  assert.deepEqual([4,5,6,7].map(i=>rows.filter(r=>r[i]==='포함').length),[190,191,182,183]);
  assert.deepEqual(rows.filter(r=>r[4]!==r[5]||r[6]!==r[7]),
    [['`base64`','0.22.1','crates.io','`MIT OR Apache-2.0`','—','포함','—','포함']]);
  assert.equal(rows.filter(r=>r[0]==='`jni-sys`').length,2);
  const proof=new URL('../../spec/internal/evidence/d08-rust-inventory-2026-12-29/packages.json',import.meta.url);
  const reference=JSON.parse(readFileSync(proof,'utf8'));
  const actual=['aarch64-linux-android','aarch64-apple-ios-sim'].flatMap((target,i)=>
    [false,true].map(ota=>{
      const lines=rows.filter(r=>r[4+2*i+Number(ota)]==='포함').map(([name,version,,license])=>
        name.slice(1,-1)+' v'+version+'\t'+(license==='미정'?'':license.slice(1,-1))).sort();
      return { target,ota,packages:lines.length,
        sha256:createHash('sha256').update(lines.join('\n')+'\n').digest('hex') };
    }));
  assert.deepEqual(actual,reference);
  assert.ok(rows.every(r=>r.slice(4).every(x=>['—','포함'].includes(x)) &&
    (r[0].startsWith('`spinon-') ? r[2]==='스피논' : ['crates.io','vendor'].includes(r[2]))));
  assert.doesNotMatch(page,/file:|\/Users\/|\/private\/|\/home\//);
});
