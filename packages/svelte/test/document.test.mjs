import test from 'node:test';
import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { readFileSync } from 'node:fs';
import { compile } from 'svelte/compiler';

const variants = {
  relations:'<script>let rel=$state(" 링크  링크 ");export function change(v){rel=v}</script><a href="/visit" {rel}>안내</a>',
  focus:'<script>let {receive}=$props();</script><input readonly onfocus={receive} onblur={receive} oninput={receive}/>',
  editor:'<script>let {receive}=$props();</script><input value="" oninput={receive}/>',
  mounted:`<script>
    import {onMount} from 'svelte';
    let {read,receive}=$props();
    let status=$state('초기');
    onMount(()=>{read();status='준비';});
  </script><a id="visit" href="/" onclick={receive}>{status}</a>`,
  transition:'<script>let {receive}=$props();let open=$state(true);</script><div ontransitionrun={receive}>{#if open}<p ontransitionend={e=>{receive(e);open=false}}>알림</p>{/if}</div>',
  click:'<script>let {receive}=$props();</script><a href="/" onclick={receive}>링크</a>',
  names:'<script>let key=$state("가");export function change(v){key=v}</script><div><button name={key}>단추</button><input name={key}/></div>',
  requiredStatic:'<input required/>',
  required:'<script>let needed=$state(true);let value=$state("");export function change(v){needed=v}</script><input {value} required={needed} oninput={e=>value=e.target.value}/>',
  limited:'<script>let limit=$state("003");export function change(v){limit=v}</script><input value="A💙다" maxlength={limit}/>',
  mode:'<script>let mode=$state("email");export function change(v){mode=v}</script><input value="A73" inputmode={mode}/>',
  enter:'<script>let mode=$state("send");export function change(v){mode=v}</script><input value="A73" enterkeyhint={mode}/>',
  labelled:'<script>let label=$state("before after");export function change(v){label=v}</script><button aria-labelledby={label}>확인</button>',
  data:'<script>let label=$state("처음");export function change(v){label=v}</script><p data-user-id={label}>자료</p>',
  reservedData:'<p data-spinon-source="42">자료</p>',
  dir:'<script>let dir=$state("RTL");export function change(v){dir=v}</script><p {dir}>글</p>',
  autoDir:'<div dir="auto">글</div>',
  theme:'<script>let ink = $state("#aabbcc"); export function change(v){ink=v}</script><p style:--ink={ink}>테마</p>',
  badTheme:'<p style:--ink={"1;--other:2"}>테마</p>',
  badTag:'<main>내용</main>',
  badRoot:'<div>하나</div><p>둘</p>',
  badAttribute:'<div title="제목">본문</div>',
  locked:'<script>let locked=$state(true);let value=$state("처음");export function change(v){locked=v}</script><input {value} readonly={locked} oninput={e=>value=e.target.value}/>',
  input:'<script>let value = $state("처음")</script><input {value} oninput={e=>value=e.target.value}/>',
};

const hooks = registerHooks({
  resolve(id,ctx,next) {
    if (id === 'svelte' || id.startsWith('svelte/')) return next(id,{...ctx,conditions:[...ctx.conditions,'svelte-custom-renderer']});
    return next(id,ctx);
  },
  load(url,context,next) {
    const file = new URL(url);
    if (!file.pathname.endsWith('.svelte')) return next(url,context);
    const {js} = compile(variants[file.searchParams.get('test')] ?? readFileSync(file,'utf8'),{
      generate:'client',experimental:{customRenderer:'@spinon/svelte/renderer'},
    });
    return {shortCircuit:true,format:'module',source:js.code};
  },
});
const {default:View} = await import('../fixture/View.svelte');
const {default:renderer} = await import('../src/renderer.mjs');
const {createDocumentRoot} = await import('../src/document.mjs');
const examples = {};
for (const name of Object.keys(variants)) {
  examples[name] = (await import('../fixture/View.svelte?test='+name)).default;
}
hooks.deregister();

function fixture() {
  let id = 0, dispatch, reject;
  const batches = [];
  const root = createDocumentRoot({
    __internal:{
      claimRenderer:()=>ops=>{
        if (reject) throw Error('저장 실패');
        batches.push(ops);
        return {documentRevision:batches.length,renderTreeRevision:batches.length};
      },
      readDocument(kind) { assert.equal(kind,8); return {value:++id}; },
    },
    onEvent(fn) { dispatch = fn; },
  });
  return {root,batches,dispatch,reject(){reject = true;}};
}

test('컴파일된 목록·조건부 요소·속성·텍스트가 한 묶음으로 반영된다',async()=>{
  const {root,dispatch,batches} = fixture();
  const view = root.mount(View);
  assert.equal(batches.length,1);
  assert.deepEqual(root.inspect().targets,[]);
  assert.throws(()=>root.mount(View),/마운트/);
  dispatch(2);
  assert.deepEqual(view.history(),[]);
  const kept = batches[0].find(op=>op.type==='setAttribute' && op.value==='c').node;
  view.update();
  await root.flush();
  assert.equal(batches.length,2);
  assert.ok(batches[1].some(op=>op.type==='insertBefore' && op.node===kept));
  assert.ok(batches[1].some(op=>op.type==='createElement' && op.name==='p'));
  assert.deepEqual(root.inspect().targets,[2]);
  view.replace();
  await root.flush();
  assert.equal(batches.length,2);
  dispatch(2);
  assert.deepEqual(view.history(),['new']);
  assert.equal(batches.length,3);
  assert.ok(batches[2].some(op=>op.type==='setText' && op.data==='확인 1'));
  await root.unmount();
  await root.flush();
  dispatch(2);
  assert.deepEqual(view.history(),['new']);
  assert.deepEqual(root.inspect().targets,[]);
  assert.equal(batches.length,4);
});

test('입력과 잘못된 노드 번호를 구분한다',async()=>{
  const {root,batches,dispatch} = fixture();
  root.mount(examples.input);
  assert.deepEqual(root.inspect().targets,[1]);
  dispatch(1);
  dispatch(4,'없음');
  assert.equal(batches.length,1);
  dispatch(1,'바뀜');
  await root.flush();
  assert.deepEqual(batches[1],[{type:'setAttribute',node:1,name:'value',value:'바뀜'}]);
  await root.unmount();
});

test('문서 거절 뒤에는 실패를 알리고 새 명령과 입력을 차단한다',async()=>{
  const {root,batches,dispatch,reject} = fixture();
  const view = root.mount(View);
  reject();
  view.update();
  await assert.rejects(root.flush(),/저장 실패/);
  assert.deepEqual(root.inspect(),{commits:1,revision:['1','1'],failed:true,targets:[]});
  dispatch(2);
  await assert.rejects(root.unmount(),/저장 실패/);
  assert.throws(()=>root.mount(View),/저장 실패/);
  assert.equal(batches.length,1);
  assert.deepEqual(view.history(),[]);
});

test('해제 직전 변경을 폐기하고 같은 루트에 다시 붙인다',async()=>{
  const {root,batches,dispatch} = fixture();
  const old = root.mount(View);
  old.update();
  const closing = root.unmount();
  assert.throws(()=>root.mount(View),/마운트/);
  await Promise.all([closing, root.unmount()]);
  await root.flush();
  assert.equal(batches.length,2);
  assert.deepEqual(batches[1],[{type:'remove',parent:0,node:1}]);
  const active = root.mount(View);
  active.update();
  await root.flush();
  const [id] = root.inspect().targets;
  assert.ok(id>2);
  dispatch(2);
  assert.deepEqual(active.history(),[]);
  dispatch(id);
  assert.deepEqual(active.history(),['old']);
  await root.unmount();
});

test('유효하지 않은 요소와 여러 루트는 발행하지 않는다',()=>{
  for (const name of ['badTag','badAttribute','badRoot','badTheme','autoDir']) {
    const {root,batches} = fixture();
    assert.throws(()=>root.mount(examples[name]),TypeError);
    assert.equal(root.inspect().failed,true);
    assert.equal(batches.length,0);
  }
});

test('조각 이동과 삽입 기준, 이벤트 해제와 미지원 입력을 확인한다',()=>{
  const a = renderer.createFragment(), b = renderer.createFragment();
  const button = renderer.createElement('button');
  const anchor = renderer.createComment('끝');
  renderer.insert(a,anchor,null);
  renderer.insert(b,button,null);
  renderer.insert(a,b,anchor);
  assert.equal(renderer.getFirstChild(b),null);
  assert.equal(renderer.getFirstChild(a),button);
  assert.equal(renderer.getNextSibling(button),anchor);
  assert.equal(renderer.getLastChild(a),anchor);
  assert.equal(renderer.getParent(button),a);
  assert.throws(()=>renderer.insert(button,a,null),/순환/);
  renderer.remove(anchor);
  assert.throws(()=>renderer.insert(a,button,anchor),/삽입/);
  const fn = ()=>{};
  renderer.addEventListener(button,'click',fn);
  renderer.removeEventListener(button,'click',fn);
  assert.equal(button.listeners.size,0);
  assert.throws(()=>renderer.addEventListener(button,'drag',fn),/이벤트/);
  assert.throws(()=>renderer.addEventListener(button,'click',fn,{capture:true}),/이벤트/);
});

test('컴파일한 style 지시자의 변수를 설정하고 해제한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.theme);
  assert.ok(batches[0].some(op=>op.name==='style'&&op.value==='--ink:#aabbcc'));
  view.change('#ddee44');
  await root.flush();
  assert.deepEqual(batches[1],[{type:'setAttribute',node:1,name:'style',value:'--ink:#ddee44'}]);
  view.change(null);
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:1,name:'style'}]);
  await root.unmount();
});

test('문단의 방향을 바꾸고 해제할 때 같은 노드를 사용한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.dir);
  const change=v=>view.change(v);
  const initial=batches[0].find(op=>op.name==='dir');
  assert.equal(initial.value,'RTL');
  change('ltr');
  await root.flush();
  assert.deepEqual(batches[1],[{...initial,value:'ltr'}]);
  change(null);
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:initial.node,name:'dir'}]);
  await root.unmount();
});

test('컴파일한 사용자 데이터 속성을 수정하고 삭제하며 도구의 예약 속성은 거부한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.data);
  const op=batches[0].find(v=>v.name==='data-user-id');
  assert.equal(op.value,'처음');
  view.change('수정');
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'수정'}]);
  view.change(null);
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  await root.unmount();
  assert.throws(()=>fixture().root.mount(examples.reservedData),TypeError);
});

test('컴파일한 읽기 전용 입력에서 해제한 동안만 이벤트를 전달한다',async()=>{
  const {root,batches,dispatch}=fixture();
  const view=root.mount(examples.locked);
  assert.ok(batches[0].some(op=>op.name==='readonly'&&op.value===''));
  dispatch(1,'무시');
  view.change(false);
  await root.flush();
  assert.deepEqual(batches[1],[{type:'removeAttribute',node:1,name:'readonly'}]);
  dispatch(1,'허용');
  await root.flush();
  assert.deepEqual(batches[2],[{type:'setAttribute',node:1,name:'value',value:'허용'}]);
  view.change(true);
  await root.flush();
  dispatch(1,'잠금');
  await root.flush();
  assert.equal(batches.length,4);
  await root.unmount();
});

test('값 없이 적은 필수 입력 속성은 빈 문자열로 반영한다',async()=>{
  const {root,batches}=fixture();
  root.mount(examples.requiredStatic);
  assert.ok(batches[0].some(op=>op.name==='required'&&op.value===''));
  await root.unmount();
});

test('필수 입력은 속성을 제거하고 복원해도 편집을 유지한다',async()=>{
  const {root,batches,dispatch}=fixture();
  const {change}=root.mount(examples.required);
  const op=batches[0].find(v=>v.name==='required');
  assert.deepEqual(op,{type:'setAttribute',node:1,name:'required',value:''});
  change(false);
  await root.flush();
  assert.deepEqual(batches[1],[{type:'removeAttribute',node:1,name:'required'}]);
  change(true);
  await root.flush();
  assert.deepEqual(batches[2],[op]);
  dispatch(1,'7');
  await root.flush();
  assert.deepEqual(batches[3],[{type:'setAttribute',node:1,name:'value',value:'7'}]);
  await root.unmount();
});

test('입력 길이 제한을 0으로 설정하고 해제해도 긴 앱 값과 같은 입력을 유지한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.limited);
  const op=batches[0].find(v=>v.name==='maxlength');
  assert.equal(op.value,'003');
  view.change(0);
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'0'}]);
  view.change(null);
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:'maxlength'}]);
  await root.unmount();
});

test('한 줄 입력에서 키보드 힌트만 설정하고 변경·제거한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.mode);
  const op=batches[0].find(v=>v.name==='inputmode');
  assert.equal(op.value,'email');
  view.change('numeric');
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'numeric'}]);
  view.change(null);
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  await root.unmount();
});

test('같은 입력에서 Enter 키 표시만 설정하고 변경·제거한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.enter);
  const op=batches[0].find(v=>v.name==='enterkeyhint');
  assert.equal(op.value,'send');
  view.change('next');
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'next'}]);
  view.change(null);
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  await root.unmount();
});

test('입력과 버튼의 name 변경과 제거만 전달한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.names);
  const ops=batches.flat().filter(op=>op.name==='name');
  assert.deepEqual(ops.map(op=>op.value),['가','가']);
  view.change('');
  await root.flush();
  assert.deepEqual(batches.at(-1),ops.map(op=>({...op,value:''})));
  view.change(null);
  await root.flush();
  assert.deepEqual(batches.at(-1),ops.map(op=>({type:'removeAttribute',node:op.node,name:'name'})));
  await root.unmount();
});

test('숫자 호출과 제출 화면에서 온 링크 이벤트를 구분한다',async()=>{
  const {root,dispatch}=fixture();
  const calls=[],receive=(...args)=>calls.push(args);
  root.mount(examples.click,{receive});
  const [id]=root.inspect().targets;
  const click=new Event('click',{cancelable:true});
  dispatch(id);
  dispatch(id,undefined,undefined,click);
  dispatch(id,'문자열');
  await root.unmount();
  dispatch(id,undefined,undefined,click);
  assert.equal(calls.length,2);
  assert.deepEqual(calls[0],[]);
  assert.equal(calls[1].length,1);
  assert.equal(calls[1][0],click);
});

test('onMount가 첫 링크를 조회한 뒤 효과의 변경을 반영하고 재마운트한다',async()=>{
  const {root,dispatch,batches}=fixture();
  const seen=[],clicks=[];
  for(const name of ['첫째','둘째']){
    const start=batches.length;
    root.mount(examples.mounted,{
      read(){seen.push(root.inspect().targets);},receive(){clicks.push(name);},
    });
    const [id]=root.inspect().targets;
    assert.ok(Number.isInteger(id));
    assert.deepEqual(seen.at(-1),[id]);
    assert.ok(batches[start].some(op=>op.type==='setAttribute'&&op.name==='id'&&op.node===id));
    assert.ok(batches[start+1].some(op=>op.type==='setText'&&op.data==='준비'));
    dispatch(id);
    await root.unmount();
    dispatch(id);
  }
  assert.notEqual(seen[0][0],seen[1][0]);
  assert.deepEqual(clicks,['첫째','둘째']);
});

test('처음부터 거절한 문서에서 마운트 효과와 입력을 실행하지 않는다',async()=>{
  const {root,dispatch,reject}=fixture();
  let calls=0;
  reject();
  const invoke=()=>calls++;
  assert.throws(()=>root.mount(examples.mounted,{read:invoke,receive:invoke}),/저장 실패/);
  await assert.rejects(root.flush(),/저장 실패/);
  dispatch(1);
  assert.equal(calls,0);
  assert.deepEqual(root.inspect().targets,[]);
});

test('접근성 이름의 참조를 바꾸고 제거해도 같은 요소를 유지한다',async()=>{
  const {root,batches}=fixture();
  const view=root.mount(examples.labelled);
  const op=batches[0].find(v=>v.name==='aria-labelledby');
  assert.equal(op.value,'before after');
  view.change('after before');
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'after before'}]);
  view.change(null);
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  await root.unmount();
});

test('한 줄 편집은 원래 이벤트를 전달하고 이전 호스트의 값 전달 방식도 유지한다',async()=>{
  const {root,dispatch}=fixture();
  const seen=[];
  const receive=e=>seen.push(e);
  root.mount(examples.editor,{receive});
  const target={value:'한',selectionStart:1,selectionEnd:1};
  const original={type:'input',target,currentTarget:target,isComposing:true};
  dispatch(2,'한',undefined,original);
  assert.equal(seen.length,0);
  dispatch(1,'한',undefined,original);
  assert.equal(seen[0],original);
  dispatch(1,'');
  assert.equal(seen[1].target.value,'');
  assert.equal(seen[1].target,seen[1].currentTarget);
  await root.unmount();
  dispatch(1,'한',undefined,original);
  assert.equal(seen.length,2);
});

test('컴파일한 읽기 전용 입력의 포커스와 해제를 전달하고 수명 밖에서 차단한다',async()=>{
  const {root,dispatch}=fixture();
  const seen=[],enter={type:'focus'},leave={type:'blur'};
  root.mount(examples.focus,{receive:e=>seen.push(e)});
  dispatch(1,undefined,undefined,enter);
  dispatch(1,'무시');
  dispatch(1,undefined,undefined,leave);
  await root.unmount();
  dispatch(1,undefined,undefined,enter);
  assert.deepEqual(seen,[enter,leave]);
  assert.equal(seen[0],enter);
});

test('링크의 관계 문자열을 원문 그대로 보내고 같은 노드에서 변경·제거한다', async () => {
  const {root,batches} = fixture();
  const view = root.mount(examples.relations);
  for (const value of ['opener',null]) {
    view.change(value);
    await root.flush();
  }
  const changes = batches.map(ops=>ops.filter(op=>op.name==='rel'));
  const id = batches[0].find(op=>op.type==='createElement'&&op.name==='a').id;
  assert.deepEqual(changes,[
    [{type:'setAttribute',node:id,name:'rel',value:' 링크  링크 '}],
    [{type:'setAttribute',node:id,name:'rel',value:'opener'}],
    [{type:'removeAttribute',node:id,name:'rel'}],
  ]);
  assert.ok(batches.slice(1).every(ops=>ops.length===1));
});

test('전환 처리기를 모든 요소에서 받고 끝난 알림을 지운다',async()=>{
  const {root,dispatch,batches}=fixture();
  const seen=[];
  root.mount(examples.transition,{receive:e=>seen.push(e.type)});
  await root.flush();
  assert.deepEqual(root.inspect().targets,[]);
  const id=name=>batches[0].find(op=>op.type==='createElement'&&op.name===name).id;
  dispatch(id('div'),undefined,undefined,{type:'transitionrun'});
  dispatch(id('p'),undefined,undefined,{type:'transitionend'});
  await root.flush();
  assert.ok(batches.at(-1).some(op=>op.type==='remove'&&op.node===id('p')));
  dispatch(id('p'),undefined,undefined,{type:'transitionend'});
  assert.deepEqual(seen,['transitionrun','transitionend']);
  await root.unmount();
});
