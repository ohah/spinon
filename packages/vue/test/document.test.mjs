import test from 'node:test';
import assert from 'node:assert/strict';
import { h, ref, Fragment, onUnmounted } from '@vue/runtime-core';
import { createDocumentRoot, createAppRoot } from '../src/document.mjs';

function fixture() {
  let id = 0, dispatch, reject;
  const batches = [];
  const host = {
    __internal: {
      claimRenderer() {
        return ops => {
          if (reject) throw Error('저장 실패');
          batches.push(ops);
          return {documentRevision: batches.length, renderTreeRevision: batches.length};
        };
      },
      readDocument(kind) { assert.equal(kind, 8); return {value:++id}; },
    },
    onEvent(fn) { dispatch = fn; },
  };
  return {root:createDocumentRoot(host), batches, dispatch, reject() { reject = true; }};
}

test('상태 변경들을 한 묶음으로 보내고 같은 키를 가진 li의 ID를 보존한다', async () => {
  const {root, batches} = fixture();
  const list = ref(['a','b','c']), selected = ref('old');
  root.mount({render:() => h('ul',{class:selected.value},[
    h(Fragment,null,list.value.map(k => h('li',{key:k},k))),
  ])});
  assert.equal(batches.length,1);
  assert.deepEqual(batches[0].filter(op=>op.type==='createText').map(op=>op.data),['a','b','c']);
  list.value = ['c','d','a'];
  selected.value = 'new';
  await root.flush();
  assert.equal(batches.length,2);
  assert.deepEqual(batches[1].filter(op=>op.type==='insertBefore'),[
    {type:'insertBefore',parent:1,node:6,before:2},
    {type:'insertBefore',parent:1,node:8,before:2},
  ]);
  assert.deepEqual(batches[1].filter(op=>op.type==='remove'),[{type:'remove',parent:1,node:4}]);
  assert.deepEqual(root.inspect().revision,['2','2']);
});

test('처리기만 바꾸면 문서 버전이 유지되며 해제와 비활성 후에는 호출되지 않는다', async () => {
  const {root, dispatch, batches} = fixture();
  const calls = [], active = ref(true), which = ref('old');
  root.mount({setup() {
    onUnmounted(()=>calls.push('unmount'));
    return () => {
      const label = which.value;
      return h('button',{disabled:!active.value,onClick:()=>calls.push(label)},'run');
    };
  }});
  assert.throws(()=>root.mount({}),/마운트/);
  which.value = 'new';
  await root.flush();
  assert.equal(batches.length,1);
  dispatch(1);
  active.value = false;
  await root.flush();
  assert.deepEqual(root.inspect().targets,[]);
  dispatch(1);
  active.value = true;
  await root.flush();
  root.unmount();
  root.unmount();
  dispatch(1);
  assert.deepEqual(calls,['new','unmount']);
  assert.deepEqual(root.inspect().targets,[]);
});

test('입력 문자열은 같은 대상의 속성 갱신에 반영한다', async () => {
  const {root, dispatch, batches} = fixture();
  const value = ref('첫째');
  root.mount({render:()=>h('input',{value:value.value,onInput:e=>{value.value=e.target.value;}})});
  dispatch(1);
  dispatch(3,'다른 노드');
  dispatch(1,'둘째');
  await root.flush();
  assert.deepEqual(batches[1],[{type:'setAttribute',node:1,name:'value',value:'둘째'}]);
});

test('거절된 묶음은 이전 번호를 유지하고 이후 입력을 막는다', async () => {
  const {root, dispatch, batches, reject} = fixture();
  const value = ref(0);
  root.mount({render:()=>h('button',{onClick:()=>value.value++},String(value.value))});
  reject();
  dispatch(1);
  await assert.rejects(root.flush(),/저장 실패/);
  assert.deepEqual(root.inspect(),{commits:1,revision:['1','1'],targets:[1],failed:true});
  dispatch(1);
  assert.equal(value.value,1);
  assert.equal(batches.length,1);
  assert.throws(()=>root.unmount(),/저장 실패/);
});

test('루트·자식·요소·속성 계약 위반을 문서 발행 전에 거부한다', () => {
  for (const make of [()=>h('main'),()=>h('input',null,'bad'),()=>h('img',null,[h('p')]),
    ()=>h('p',{onClick(){}}),()=>h('a',{href:22}),()=>h('input',{onChange(){}}),
    ()=>h('div',{innerHTML:'bad'}),()=>h('button',{disabled:'true'}),
    ()=>h(Fragment,null,[h('p'),h('p')]),()=>'text']) {
    const {root,batches} = fixture();
    assert.throws(()=>root.mount({render: make}),TypeError);
    assert.equal(batches.length,0);
    assert.equal(root.inspect().failed,true);
  }
  const {root,batches} = fixture();
  root.mount({render:()=>h('button',{disabled:'',onClick(){}},'닫힘')});
  assert.deepEqual(root.inspect().targets,[]);
  assert.ok(batches[0].some(op=>op.type==='setAttribute' && op.name==='disabled'));
  assert.throws(()=>createAppRoot({__internal:{readDocument:()=>({value:0})}}),/요소/);
});

test('기존 앱 컨테이너만 빌려서 마운트하고 다시 비운다', async () => {
  let id = 100, batch;
  const tree = new Map([[0,['#document',12]],[12,['HTML',18]],[18,['BODY',20]],[20,['MAIN']]]);
  const root = createAppRoot({
    __internal: {
      claimRenderer:()=>ops=>{batch=ops;return {documentRevision:1n,renderTreeRevision:2n};},
      readDocument(kind,key,index) {
        if (kind === 8) return {value:id++};
        const [text,...children] = tree.get(key);
        if (kind === 7) return {text:'app'};
        if (kind === 3) return {value:children.length};
        if (kind === 4) return {value:children[index]};
        return {text};
      },
    },
    onEvent(){},
  });
  root.mount({render:()=>h('p',null,'첫 화면')});
  assert.deepEqual(batch.at(-1),{type:'append',parent:20,node:100});
  root.unmount();
  assert.deepEqual(batch,[{type:'remove',parent:20,node:100}]);
  await root.flush();
});

test('반응형 style 객체에서 바뀐 변수와 사라진 변수만 다시 반영한다',async()=>{
  const {root,batches}=fixture();
  const theme=ref({'--ink':'#119966','--gap':'12px'});
  root.mount({render:()=>h('p',{style:theme.value},'테마')});
  assert.ok(batches[0].some(op=>op.name==='style'&&op.value==='--ink:#119966;--gap:12px'));
  theme.value={'--gap':'1.5em'};
  await root.flush();
  assert.deepEqual(batches[1],[{type:'setAttribute',node:1,name:'style',value:'--gap:1.5em'}]);
  theme.value=null;
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:1,name:'style'}]);
});

test('문단의 방향을 바꾸고 해제할 때 같은 노드를 사용한다',async()=>{
  const {root,batches}=fixture();
  const value=ref('RTL');
  root.mount({render:()=>h('div',{dir:value.value},'글')});
  const change=v=>{value.value=v};
  assert.throws(()=>fixture().root.mount({render:()=>h('p',{dir:'auto'},'글')}),TypeError);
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

test('사용자 데이터가 바뀌면 해당 속성만 반영하고 내부 예약 이름은 거부한다',async()=>{
  const {root,batches}=fixture();
  const name=ref('처음');
  root.mount({render:()=>h('p',{'data-user-id':name.value},'자료')});
  const op=batches[0].find(v=>v.name==='data-user-id');
  assert.equal(op.value,'처음');
  name.value='수정';
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'수정'}]);
  name.value=null;
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  root.unmount();
  assert.throws(()=>fixture().root.mount({render:()=>h('p',{'data-spinon-source':'42'})}),TypeError);
});

test('읽기 전용의 빈 속성과 해제를 실제 입력 처리기에 반영한다',async()=>{
  const {root,batches,dispatch}=fixture();
  const locked=ref(''), values=[];
  root.mount({render:()=>h('input',{readonly:locked.value,onInput:e=>values.push(e.target.value)})});
  assert.ok(batches[0].some(op=>op.name==='readonly'&&op.value===''));
  dispatch(1,'처음');
  locked.value=false;
  await root.flush();
  assert.deepEqual(batches[1],[{type:'removeAttribute',node:1,name:'readonly'}]);
  dispatch(1,'허용');
  locked.value=true;
  await root.flush();
  dispatch(1,'다시 잠금');
  assert.deepEqual(values,['허용']);
  root.unmount();
});

test('필수 입력에 빈 값 이외의 문자열을 전달하거나 다른 요소에 쓰면 거절한다',()=>{
  for(const [tag,required] of [['input','false'],['input','true'],['button','']]){
    const {root,batches}=fixture();
    assert.throws(()=>root.mount({render:()=>h(tag,{required})}),TypeError);
    assert.deepEqual(batches,[]);
  }
});

test('필수 입력은 속성을 제거하고 복원해도 편집을 유지한다',async()=>{
  const {root,batches,dispatch}=fixture();
  const needed=ref(''), values=[];
  root.mount({render:()=>h('input',{required:needed.value,onInput:e=>values.push(e.target.value)})});
  const change=v=>{needed.value=v;};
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
  assert.deepEqual(values,['7']);
  root.unmount();
});

test('입력 길이 제한을 0으로 설정하고 해제해도 긴 앱 값과 같은 입력을 유지한다',async()=>{
  const {root,batches}=fixture();
  const limit=ref('003');
  root.mount({render:()=>h('input',{maxlength:limit.value,value:'A💙다'})});
  const op=batches[0].find(v=>v.name==='maxlength');
  assert.equal(op.value,'003');
  limit.value=0;
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'0'}]);
  limit.value=null;
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:'maxlength'}]);
  root.unmount();
});

test('한 줄 입력에서 키보드 힌트만 설정하고 변경·제거한다',async()=>{
  const {root,batches}=fixture();
  const mode=ref('email');
  root.mount({render:()=>h('input',{inputmode:mode.value,value:'A73'})});
  const op=batches[0].find(v=>v.name==='inputmode');
  assert.equal(op.value,'email');
  mode.value='numeric';
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'numeric'}]);
  mode.value=null;
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  root.unmount();
});

test('같은 입력에서 Enter 키 표시만 설정하고 변경·제거한다',async()=>{
  const {root,batches}=fixture();
  const mode=ref('send');
  root.mount({render:()=>h('input',{enterkeyhint:mode.value,value:'A73'})});
  const op=batches[0].find(v=>v.name==='enterkeyhint');
  assert.equal(op.value,'send');
  mode.value='next';
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'next'}]);
  mode.value=null;
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  root.unmount();
});

test('입력과 버튼의 name 변경과 제거만 전달한다',async()=>{
  const {root,batches}=fixture();
  const name=ref('가');
  root.mount({render:()=>h('div',{},[h('button',{name:name.value},'단추'),h('input',{name:name.value})])});
  const ops=batches.flat().filter(op=>op.name==='name');
  assert.deepEqual(ops.map(op=>op.value),['가','가']);
  name.value='';
  await root.flush();
  assert.deepEqual(batches.at(-1),ops.map(op=>({...op,value:''})));
  name.value=null;
  await root.flush();
  assert.deepEqual(batches.at(-1),ops.map(op=>({type:'removeAttribute',node:op.node,name:'name'})));
  await root.unmount();
});

test('숫자 호출과 제출 화면에서 온 링크 이벤트를 구분한다',async()=>{
  const {root,dispatch}=fixture();
  const calls=[],receive=(...args)=>calls.push(args);
  root.mount({render:()=>h('a',{href:'/',onClick:receive},'링크')});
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

test('접근성 이름의 참조를 바꾸고 제거해도 같은 요소를 유지한다',async()=>{
  const {root,batches}=fixture();
  const name=ref('before after');
  root.mount({render:()=>h('button',{'aria-labelledby':name.value},'확인')});
  const op=batches[0].find(v=>v.name==='aria-labelledby');
  assert.equal(op.value,'before after');
  name.value='after before';
  await root.flush();
  assert.deepEqual(batches[1],[{...op,value:'after before'}]);
  name.value=null;
  await root.flush();
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  await root.unmount();
});

test('한 줄 편집은 원래 이벤트를 전달하고 이전 호스트의 값 전달 방식도 유지한다',async()=>{
  const {root,dispatch}=fixture();
  const seen=[];
  const receive=e=>seen.push(e);
  root.mount({render:()=>h('input',{value:'',onInput:receive})});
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

test('읽기 전용 입력의 포커스 처리기를 바꾸고 제거한다',async()=>{
  const {root,dispatch,batches}=fixture();
  const seen=[],enabled=ref(true);
  const enter={type:'focus'},leave={type:'blur'};
  root.mount({render:()=>h('input',{readonly:'',onInput:()=>seen.push('편집'),
    onFocus:enabled.value?e=>seen.push(e):null,onBlur:e=>seen.push(e)})});
  dispatch(1,undefined,undefined,enter);
  enabled.value=false;
  await root.flush();
  dispatch(1,undefined,undefined,enter);
  dispatch(1,'무시');
  dispatch(1,undefined,undefined,leave);
  assert.equal(batches.length,1);
  await root.unmount();
  dispatch(1,undefined,undefined,leave);
  assert.deepEqual(seen,[enter,leave]);
  assert.equal(seen[1],leave);
});

test('링크의 관계 문자열을 원문 그대로 보내고 같은 노드에서 변경·제거한다', async () => {
  const {root,batches} = fixture();
  const rel = ref(' 링크  링크 ');
  root.mount({render:()=>h('a',{href:'/visit',rel:rel.value},'안내')});
  for (const value of ['opener',null]) {
    rel.value = value;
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

test('템플릿의 전환 처리기를 모든 요소에서 받고 웹에서 불리지 않는 이름은 거부한다',async()=>{
  const {root,dispatch,batches}=fixture();
  const seen=[],open=ref(true);
  // @transitionend는 onTransitionend로 컴파일된다.
  root.mount({render:()=>h('div',{onTransitionrun:e=>seen.push(e.type)},
    open.value?h('p',{onTransitionend:e=>{seen.push(e.propertyName);open.value=false;}},'알림'):null)});
  assert.deepEqual(root.inspect().targets,[]);
  dispatch(1,undefined,undefined,{type:'transitionrun'});
  dispatch(2,undefined,undefined,{type:'transitionend',propertyName:'opacity'});
  await root.flush();
  assert.deepEqual(batches[1],[{type:'remove',parent:1,node:2}]);
  dispatch(2,undefined,undefined,{type:'transitionend',propertyName:'opacity'});
  assert.deepEqual(seen,['transitionrun','opacity']);
  const other=fixture();
  assert.throws(()=>other.root.mount({render:()=>h('div',{onTransitionEnd(){}})}),/Vue 속성/);
});
