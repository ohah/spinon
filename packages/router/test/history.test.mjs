import test from 'node:test';
import assert from 'node:assert/strict';
import {createMemoryRouter,createBrowserRouter,RouterError} from '../src/index.mjs';

const routes=['/','/feed','/feed/42','/한글'];
const problem=code=>error=>error instanceof RouterError && error.code===code;

test('메모리에서 중복 검색 조건, 교체와 반복 방문을 구분한다',()=>{
  const initial='/feed?q=1&q=한글#목록';
  const r=createMemoryRouter({routes,initial});
  const first=r.current();
  assert.ok(Object.isFrozen(first));
  assert.equal(first.pathname,'/feed');
  assert.deepEqual(new URLSearchParams(first.search).getAll('q'),['1','한글']);
  assert.equal(decodeURIComponent(first.hash),'#목록');
  assert.equal(r.back(),false);
  const again=r.push(initial);
  assert.notEqual(again.key,first.key);
  const detail=r.replace('/feed/42?tab=comments');
  assert.equal(detail.search,'?tab=comments');
  assert.notEqual(detail.key,again.key);
  assert.equal(r.back(),true);
  assert.equal(r.current(),first);
  assert.equal(r.back(),false);
  assert.equal(r.push('/%ED%95%9C%EA%B8%80').href,encodeURI('/한글'));
  r.close();
  r.close();
  for(const act of [r.current,r.canBack,r.back,()=>r.push('/'),()=>r.subscribe(()=>{})])
    assert.throws(act,problem('CLOSED'));
});

test('외부 주소·모호한 경로·등록 오류는 방문과 구독 상태를 바꾸지 않는다',()=>{
  assert.throws(()=>createMemoryRouter({routes:['/feed','/group/../feed']}),problem('ROUTES'));
  assert.throws(()=>createMemoryRouter({routes:['/feed']}),problem('UNREGISTERED'));
  assert.throws(()=>createMemoryRouter({routes:['/feed?a']}),problem('ROUTES'));
  const r=createMemoryRouter({routes});
  let calls=0;
  r.subscribe(()=>calls++);
  const first=r.current();
  for(const path of ['https://example.com','//example.com/','/\\else','/..//else','javascript:1','/\r/','/feed?x=%z','relative',null])
    assert.throws(()=>r.replace(path),problem('INVALID_URL'));
  assert.throws(()=>r.push('/unknown'),problem('UNREGISTERED'));
  assert.equal(r.current(),first);
  assert.equal(calls,0);
  r.push('/feed');
  assert.equal(calls,1);
});

test('구독 순서, 해제와 중첩 이동 거부, 통지 중 예외 뒤에도 새 위치를 보존한다',()=>{
  const r=createMemoryRouter({routes});
  const seen=[];
  const stop=r.subscribe(location=>{
    assert.equal(r.current(),location);
    assert.throws(()=>r.push('/'),problem('BUSY'));
    remove();
    seen.push('first');
    throw new Error('구독 실패');
  });
  const remove=r.subscribe(()=>seen.push('removed'));
  const handler=x=>seen.push(x.pathname);
  const a=r.subscribe(handler),b=r.subscribe(handler);
  assert.throws(()=>r.push('/feed'),AggregateError);
  assert.deepEqual(seen,['first','/feed','/feed']);
  assert.equal(r.current().pathname,'/feed');
  stop(); stop(); a();
  r.back();
  assert.equal(seen.at(-1),'/');
  b();
  r.push('/feed/42');
  assert.equal(seen.length,4);
});

function host() {
  const list=[{href:'/',state:null}];
  let i=0, listener;
  const write=(state,href)=>{ list[i]={state,href}; };
  return {
    get location(){return new URL(list[i].href,'https://example.org');},
    history:{
      get length(){return list.length;},
      get state(){return list[i].state;},
      replaceState(s,_,href){ write(s,href); },
      pushState(s,_,href){ list.splice(++i); write(s,href); },
      back(){},
    },
    addEventListener(_,fn){ listener=fn; },
    removeEventListener(_,fn){ assert.equal(listener,fn);listener=null; },
    pop(index){ i=index;listener({state:list[i].state}); },
  };
}

test('첫 기록이 저장되지 않으면 소유권을 놓고 새로 연결할 수 있다',()=>{
  const browser=host();
  const replace=browser.history.replaceState;
  browser.history.replaceState=()=>{};
  assert.throws(()=>createBrowserRouter({routes,browser}),problem('BROWSER'));
  browser.history.replaceState=(...args)=>{
    replace(...args);
    assert.throws(()=>createBrowserRouter({routes,browser}),problem('OWNER'));
  };
  createBrowserRouter({routes,browser}).close();
});

for(const method of ['push','replace']){
  test('웹 '+method+' 취소 후 주소와 키를 유지하고 같은 라우터로 재시도한다',()=>{
    const browser=host(),r=createBrowserRouter({routes,browser});
    const name=method+'State',write=browser.history[name];
    const calls=[];
    r.subscribe(value=>calls.push(value));
    for(const to of ['/feed?a=1&a=2#list','/feed?a=1&a=2#list']){
      const first=r.current(),count=calls.length,canBack=r.canBack();
      browser.history[name]=()=>{};
      assert.throws(()=>r[method](to),problem('BROWSER'));
      assert.equal(r.current(),first);
      assert.equal(r.canBack(),canBack);
      assert.equal(calls.length,count);
      browser.history[name]=(state,title,href)=>{
        for(const move of [r.back,()=>r.push('/'),()=>r.replace('/')])assert.throws(move,problem('BUSY'));
        write(structuredClone(state),title,href);
        assert.throws(()=>r.push('/'),problem('BUSY'));
      };
      const next=r[method](to);
      assert.notEqual(next.key,first.key);
      assert.equal(browser.history.state.__spinon_visit_v1.key,next.key);
      assert.equal(r.current(),next);
      assert.deepEqual(calls.slice(count),[next]);
    }
    r.close();
  });
}

test('저장 중 바뀐 주소·소유자·키·깊이와 다른 기록의 부가 데이터는 통지하거나 덮어쓰지 않는다',()=>{
  for(const patch of [{href:'/'},{owner:'other'},{key:'other'},{depth:77},{extra:true},null]){
    const browser=host(),r=createBrowserRouter({routes,browser});
    const first=r.current(),write=browser.history.pushState;
    let calls=0;
    r.subscribe(()=>calls++);
    browser.history.pushState=(state,title,href)=>{
      if(patch)Object.assign(state.__spinon_visit_v1,patch);
      else state.editor=1;
      write(state,title,patch?.href ?? href);
    };
    assert.throws(()=>r.push('/feed'),problem('BROWSER'));
    assert.equal(r.current(),first);
    assert.equal(calls,0);
    const stored=structuredClone(browser.history.state);
    assert.throws(()=>r.replace('/'),problem('OWNER'));
    assert.deepEqual(browser.history.state,stored);
    r.close();
  }
});

test('기록을 다시 읽을 때 원래 소유자의 상태와 다른 필드가 섞이면 거부한다',()=>{
  for(const change of [
    state=>{state.editor=1;},
    state=>{state.__spinon_visit_v1.editor=1;},
    state=>{state.__spinon_visit_v1.owner='';},
    state=>{state.__spinon_visit_v1.depth=-1;},
  ]){
    const browser=host(),r=createBrowserRouter({routes,browser});
    const state=browser.history.state;
    change(state);
    assert.throws(r.canBack,problem('OWNER'));
    r.close();
    assert.throws(()=>createBrowserRouter({routes,browser}),problem('OWNER'));
    assert.equal(browser.history.state,state);
  }
});

test('복원한 기록 객체를 나중에 고쳐도 활성 방문 정보는 바뀌지 않는다',()=>{
  for(const restore of ['초기화','복귀']){
    const browser=host();
    let r=createBrowserRouter({routes,browser});
    if(restore==='초기화'){
      r.close();
      r=createBrowserRouter({routes,browser});
    }else{
      r.push('/feed');
      browser.pop(0);
    }
    const state=browser.history.state;
    state.__spinon_visit_v1.href='/feed';
    browser.history.replaceState(state,'','/feed');
    assert.throws(r.canBack,problem('OWNER'));
    assert.throws(()=>r.replace('/'),problem('OWNER'));
    r.close();
  }
});

test('실제 브라우저의 키와 다른 popstate는 구독자에게 알리지 않고 닫는다',()=>{
  const browser=host();
  let pop;
  browser.addEventListener=(_,fn)=>{pop=fn;};
  browser.removeEventListener=(_,fn)=>{assert.equal(fn,pop);pop=null;};
  const r=createBrowserRouter({routes,browser});
  const state=structuredClone(browser.history.state);
  r.push('/');
  let calls=0;
  r.subscribe(()=>calls++);
  assert.throws(()=>pop({state}),problem('OWNER'));
  assert.equal(calls,0);
  assert.equal(pop,null);
  assert.throws(r.current,problem('CLOSED'));
});

test('pushState 안에서 직접 보낸 popstate는 취소를 성공으로 바꾸거나 대기를 풀 수 없다',()=>{
  const browser=host(),r=createBrowserRouter({routes,browser});
  const first=r.current();
  let calls=0;
  r.subscribe(()=>calls++);
  browser.history.pushState=()=>{
    browser.pop(0);
    assert.throws(()=>r.replace('/'),problem('BUSY'));
  };
  assert.throws(()=>r.push('/feed'),problem('BROWSER'));
  assert.equal(r.current(),first);
  assert.equal(calls,0);
  r.close();
});

test('동기 쓰기 중 닫힌 라우터는 종료 후 위치를 반환하지 않는다',()=>{
  const browser=host(),r=createBrowserRouter({routes,browser});
  const push=browser.history.pushState;
  browser.history.pushState=(...args)=>{push(...args);r.close();};
  assert.throws(()=>r.push('/feed'),problem('CLOSED'));
  const next=createBrowserRouter({routes,browser});
  assert.equal(next.current().href,'/feed');
  next.close();
});

test('웹은 실제 기록 변경 통지에 맞춰 이동하며 한 소유자만 허용한다',()=>{
  const browser=host();
  const r=createBrowserRouter({routes,browser});
  assert.throws(()=>createBrowserRouter({routes,browser}),problem('OWNER'));
  const first=r.current(),log=[];
  r.subscribe(e=>log.push(e.href));
  assert.equal(r.canBack(),false);
  const second=r.push('/feed?q=a');
  assert.equal(r.canBack(),true);
  assert.equal(r.back(),true);
  assert.equal(r.current(),second);
  assert.equal(r.canBack(),false);
  assert.throws(()=>r.back(),problem('BUSY'));
  assert.throws(()=>r.replace('/'),problem('BUSY'));
  browser.pop(0);
  assert.equal(r.current().key,first.key);
  assert.equal(r.canBack(),false);
  assert.equal(r.back(),false);
  browser.pop(1);
  assert.equal(r.current().key,second.key);
  assert.deepEqual(log,['/feed?q=a','/','/feed?q=a']);
  r.close();
  const after=createBrowserRouter({routes,browser});
  assert.deepEqual(after.current(),second);
  browser.pop(0);
  after.push('/feed/42');
  assert.equal(browser.history.length,2);
  browser.history.pushState({foreign:true},'','/feed');
  assert.throws(()=>after.back(),problem('OWNER'));
  after.close();
  assert.throws(()=>createBrowserRouter({routes,browser}),problem('OWNER'));
  assert.equal(browser.history.state.foreign,true);
});

test('브라우저 쓰기나 이동 요청 실패 후 다시 시도할 수 있다',()=>{
  const browser=host();
  const r=createBrowserRouter({routes,browser});
  const original=r.current();
  const push=browser.history.pushState;
  browser.history.pushState=()=>{ throw Error('기록 쓰기 실패'); };
  assert.throws(()=>r.push('/feed'),/기록 쓰기 실패/);
  assert.equal(r.current(),original);
  browser.history.pushState=push;
  r.push('/feed');
  browser.history.back=()=>{ throw Error('이동 실패'); };
  assert.throws(()=>r.back(),/이동 실패/);
  assert.equal(r.replace('/feed/42').pathname,'/feed/42');
});

test('메모리 기록은 구독 중에도 새 위치에서 돌아갈 수 있는지 알려준다',()=>{
  const r=createMemoryRouter({routes});
  const states=[];
  r.subscribe(()=>states.push(r.canBack()));
  assert.equal(r.canBack(),false);
  r.replace('/feed');
  r.push('/feed/42');
  r.replace('/feed');
  r.push('/');
  r.back();
  r.back();
  assert.deepEqual(states,[false,true,true,true,true,false]);
  assert.equal(r.back(),false);
});

test('수신 링크는 시작 시 교체하고 실행 중에는 같은 주소를 중복해 쌓지 않는다',()=>{
  const name=Symbol.for('spinon.router.receive');
  const links={notFound:'/missing'};
  const opts={routes:[...routes,'/missing'],links};
  assert.throws(()=>createMemoryRouter({routes,links}),problem('UNREGISTERED'));
  const r=createMemoryRouter(opts);
  try {
    const open=globalThis[name];
    assert.throws(()=>createMemoryRouter(opts),problem('OWNER'));
    open('/feed/42?tab=comments',true);
    const first=r.current();
    assert.equal(first.href,'/feed/42?tab=comments');
    assert.equal(r.canBack(),false);
    open('/feed?q=1&q=2#list',false);
    const again=r.current();
    open(again.href,false);
    assert.equal(r.current(),again);
    r.back();
    assert.equal(r.current(),first);
    assert.equal(r.canBack(),false);
    for (const invalid of ['//evil','/feed/../feed','/feed/%2E%2e/feed','/feed%2F42','/feed%5c42',
      '/feed%252F42','/feed\\42','/feed?x=%00','/feed?x=\n','/feed?x=%','/unknown','http://app/feed',
      '/feed?'+'a'.repeat(2043),null,undefined]){
      open(invalid,false);
      assert.equal(r.current().href,'/missing');
      r.back();
      assert.equal(r.current(),first);
    }
    open("/feed?value=');throw%20Error();//",false);
    assert.equal(r.current().pathname,'/feed');
    r.close();
    assert.equal(globalThis[name],undefined);
    assert.throws(()=>open('/feed',true),problem('CLOSED'));
    createMemoryRouter(opts).close();
  } finally { r.close(); }
});
