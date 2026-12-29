import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {parse,leakStatus,collectSoak,checkTransitions} from './devices.mjs';
import {checkUpdate} from './update-result.mjs';

const examples=fileURLToPath(new URL('../../spec/internal/evidence/x01-import-2026-12-28/',import.meta.url));
test('보관 자료 재검사에서 장치 선택 인자를 받지 않고 실행할 때 실기기 이름을 거절한다',()=>{
  assert.equal(parse(['--verify','old']).mode,'--verify');
  assert.equal(parse(['--verify-soak','old']).mode,'--verify-soak');
  const ios='11111111-2222-3333-4444-555555555555';
  const args=['--run','new','emulator-5584',ios,'socket'];
  assert.equal(parse(args).ios,ios);
  for(const invalid of [[],['--verify','old','device'],['--run','new'],args.slice(0,4),
    ['--soak','new','device',ios],['--soak','new','emulator-5584','booted'],[...args,'again']]){
    assert.throws(()=>parse(invalid));
  }
});

test('누수 검사가 값을 얻지 못했을 때 0건으로 기록하지 않는다',()=>{
  const clean={status:0,leaks:0,bytes:0};
  const unknown={status:255,leaks:null,bytes:null};
  assert.equal(leakStatus([clean,clean]),'zero');
  assert.equal(leakStatus([unknown,clean]),'unavailable');
  assert.equal(leakStatus([clean,{...clean,status:null}]),'unavailable');
  assert.equal(leakStatus([unknown,{status:1,leaks:1,bytes:16}]),'detected');
  assert.throws(()=>leakStatus([]));
});

test('업데이트 21단계에서 실행 순서와 복구 이유, 대상, 전송 객체와 화면이 일치해야 한다',()=>{
  for(const bundler of ['vite','rspack'])for(const platform of ['android','ios']){
    const dir=join(examples,bundler+'-ota',platform);
    const data=JSON.parse(readFileSync(join(dir,'result.json')));
    const verify=value=>checkUpdate(dir,bundler,platform,value);
    assert.equal(verify(data).observations,21);
    for(const edit of [
      d=>{d.bundler='other';},
      d=>{d.platform='other';},
      d=>{d.device.version='0';},
      d=>{d.graphs.A.snapshotId='local:'+'-'.repeat(36);},
      d=>{d.graphs.B.chunks++;},
      d=>{d.graphs.B.objects['extra.bin']=d.graphs.B.objects['app.js'];},
      d=>{d.graphs.D.manifest=d.graphs.C.manifest;},
      d=>{d.observations[0].rows.push(d.observations[0].rows.find(r=>r.label==='열기'));},
      d=>d.observations.pop(),
      d=>{d.observations[0].name='../invalid';},
      d=>{d.observations[0].png=d.observations[1].png;},
      d=>{d.observations[2].state.trial=false;},
      d=>{d.observations[4].state.starting=false;},
      d=>{d.observations[10].state.attempt--;},
      d=>{d.observations[12].state.reports.reverse();},
      d=>{d.observations[14].state.highWater--;},
      d=>{d.observations[15].state.reports[2].fallback=d.graphs.A.snapshotId;},
      d=>{d.observations[17].rows=[];},
      d=>{d.observations[20].state=d.observations[0].state;},
      d=>{d.graphs.F.objects['spacing.css']=d.graphs.B.objects['spacing.css'];},
      d=>{d.graphs.F.transfer.fetched=2;},
    ]){
      const copy=structuredClone(data);
      edit(copy);
      assert.throws(()=>verify(copy),assert.AssertionError);
    }
  }
});

test('장시간 수집은 한쪽이 실패해도 다음 기기를 검사하고 전체는 실패한다',()=>{
  const ids={ios:'simulator',android:'avd'};
  for(const fail of [[],['ios'],['android'],['ios','android'],['copy-ios']]){
    const seen=[];
    const run=(file,[dir,p,id,kind])=>{
      assert.equal(file,'lifecycle/run.mjs');
      assert.deepEqual([dir,id,kind],[join('work',p),ids[p],'full']);
      seen.push(p);
      if(fail.includes(p))throw Error('중단');
    };
    const copy=(from,to,files)=>{
      assert.equal(to,from.replace('work','records'));
      assert.deepEqual(files,['initial.png','end.png','recovered.png','run.json']);
      if(fail.includes('copy-ios')&&to===join('records','ios'))throw Error('복사 실패');
      seen.push(to);
    };
    const collect=()=>collectSoak('work','records',ids,run,copy);
    if(fail.length)assert.throws(collect,e=>e instanceof AggregateError&&e.errors.length===fail.length);
    else collect();
    assert.deepEqual(seen,['ios','android'].flatMap(p=>fail.includes(p)||fail.includes('copy-'+p)?[p]:[p,join('records',p)]));
  }
});

test('iOS의 홈 전환은 회차마다 활동 복귀 전 백그라운드 또는 일시 정지를 확인한다',()=>{
  const cycles=Array.from({length:30},(_,i)=>({stage:'cycle',screens:[
    {phase:'active',transition:i%2?['foreground','unknown','home','suspended']:['home','background']},
  ]}));
  assert.deepEqual(checkTransitions(cycles),{background:15,suspended:15});
  assert.throws(()=>checkTransitions(cycles.slice(1)));
  for(const transition of [null,[],['foreground'],['timeout'],['terminated','home','background'],['background'],
    ['foreground','suspended'],['home','timeout'],['background','home','suspended'],
    ['foreground','foreground','home','suspended'],['unknown','home','bogus']]){
    const next=structuredClone(cycles);
    next[3].screens[0].transition=transition;
    assert.throws(()=>checkTransitions(next));
  }
  for(const change of [s=>{delete s[0].transition;},s=>{s[0].phase='pressed';},s=>s.push(s[0])]){
    const next=structuredClone(cycles);
    change(next[2].screens);
    assert.throws(()=>checkTransitions(next));
  }
});
