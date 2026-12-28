import test from 'node:test';
import assert from 'node:assert/strict';
import { createMemoryRouter } from '../src/index.mjs';
import { routeStore,routeLink } from '@spinon/router/svelte';

const create=()=>createMemoryRouter({routes:['/','/detail','/missing'],links:{notFound:'/missing'}});
const slot=Symbol.for('spinon.router.receive');

test('첫 구독과 링크·뒤로 가기 모두 원래 기록과 같은 키를 전한다',()=>{
  const router=create();
  try {
    const store=routeStore(router);
    const rows=[],other=[];
    const stop=store.subscribe(row=>rows.push(row));
    assert.deepEqual(rows,[{...router.current(),canBack:false}]);
    assert.ok(Object.isFrozen(rows[0]));
    assert.throws(()=>store.subscribe(1),{code:'SUBSCRIBER'});
    const unsubscribe=store.subscribe(row=>other.push(row));
    const target='/detail?q=1&q=2#a';
    routeLink(router,target)();
    assert.equal(rows.length,2);
    assert.deepEqual(rows[1],{...router.current(),canBack:true});
    assert.equal(rows[1].href,target);
    assert.deepEqual(other,rows);
    globalThis[slot](target,false);
    assert.equal(rows.length,2);
    stop();
    stop();
    globalThis[slot]('/bad',false);
    assert.equal(other[2].href,'/missing');
    assert.equal(router.back(),true);
    assert.deepEqual(other[3],rows[1]);
    assert.equal(router.back(),true);
    assert.deepEqual(other[4],rows[0]);
    assert.equal(rows.length,2);
    unsubscribe();
    router.push('/detail');
    assert.equal(other.length,5);
  } finally { router.close(); }
  assert.equal(globalThis[slot],undefined);
  assert.throws(()=>routeStore(router).subscribe(()=>{}),{code:'CLOSED'});
});

test('첫 통지 예외는 기록에 구독자를 남기지 않는다',()=>{
  const router=create();
  try {
    let count=0;
    assert.throws(()=>routeStore(router).subscribe(()=>{count++;throw Error('first');}),/first/);
    router.push('/detail');
    assert.equal(count,1);
  } finally { router.close(); }
});

test('웹 링크는 기본 이동 한 번만 막고 수정 키·다른 창·다운로드는 유지한다',()=>{
  const router=create();
  try {
    let count=0;
    const event={button:0,preventDefault(){count++;}};
    const move=routeLink(router,'/detail',{replace:true});
    const home=router.current();
    for (const change of [{defaultPrevented:true},{button:1},{button:2},{ctrlKey:true},
      {shiftKey:true},{altKey:true},{metaKey:true},{currentTarget:{target:'_blank'}},
      {currentTarget:{hasAttribute:name=>name==='download'}}]) move({...event,...change});
    assert.equal(count,0);
    assert.equal(router.current(),home);
    move({...event,currentTarget:{target:'_SELF'}});
    assert.equal(count,1);
    assert.equal(router.current().href,'/detail');
    assert.equal(router.canBack(),false);
    assert.throws(()=>routeLink(router,'/wrong')(),{code:'UNREGISTERED'});
    assert.throws(()=>routeLink(router,'//elsewhere')(),{code:'INVALID_URL'});
    assert.throws(()=>routeLink(router,'/',{replace:1}),{code:'ROUTES'});
    assert.equal(router.canBack(),false);
    assert.equal(router.current().href,'/detail');
  } finally { router.close(); }
});
