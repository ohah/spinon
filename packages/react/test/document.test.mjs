import assert from 'node:assert/strict';
import test from 'node:test';
import { unstable_IdlePriority as IdlePriority, unstable_scheduleCallback as schedule } from 'scheduler';
import { createElement as h, useState, Fragment } from 'react';
import { createDocumentRoot } from '../src/document.mjs';
import { LocalWebView } from '../src/local-web-view.mjs';

function fixture() {
  let id = 0;
  let event;
  let reject = false;
  const batches = [];
  const root = createDocumentRoot({
    __internal: {
      claimRenderer: () => ops => {
        if (reject) throw Error('묶음 거절');
        batches.push(ops);
        return { documentRevision: BigInt(batches.length), renderTreeRevision: BigInt(batches.length) };
      },
      readDocument: kind => {
        assert.equal(kind, 8);
        return { value: ++id };
      },
    },
    onEvent(callback) { event = callback; },
  });
  return { root, batches, event, reject() { reject = true; } };
}

test('혼합 텍스트와 속성을 한 번에 발행하고 키 이동 시 ID를 유지한다', () => {
  const { root, batches } = fixture();
  const list = (keys, name) => h('ul', { className: name }, keys.map(key => h('li', { key }, key)));
  root.render(list(['a', 'b', 'c'], 'old'));
  root.render(list(['c', 'd', 'a']));
  assert.equal(batches.length, 2);
  assert.deepEqual(batches[1].filter(op => op.type === 'insertBefore'), [
    { type: 'insertBefore', parent: 1, node: 6, before: 2 },
    { type: 'insertBefore', parent: 1, node: 8, before: 2 },
  ]);
  assert.deepEqual(batches[1].filter(op => op.type.startsWith('remove')), [
    { type: 'removeAttribute', node: 1, name: 'class' }, { type: 'remove', parent: 1, node: 4 },
  ]);
});

test('함수만 교체할 때 문서 갱신을 생략하고 비활성 및 분리된 대상은 무시한다', () => {
  const { root, batches, event } = fixture();
  const calls = [];
  const button = (name, disabled) => h('button', { disabled, onClick: () => calls.push(name) }, '클릭');
  root.render(button('old', false));
  root.render(button('new', false));
  event(1);
  assert.equal(batches.length, 1);
  root.render(button('off', true));
  event(1);
  root.render(h('a', { href: '/', onClick: () => calls.push('a') }, '링크'));
  event(1);
  event(3);
  root.render(h('a', { href: '/' }, '링크'));
  event(3);
  root.unmount();
  event(3);
  assert.deepEqual(calls, ['new', 'a']);
  assert.equal(batches.length, 4);
});

test('버튼 처리기의 상태 변경은 같은 텍스트에 반영한다', () => {
  function Button() {
    const [n, set] = useState(0);
    return h('button', { onClick: () => set(n + 1) }, '현재 ', n);
  }
  const { root, event, batches } = fixture();
  root.render(h(Button));
  event(1);
  event(1);
  assert.deepEqual(batches.slice(1), ['1', '2'].map(data => [{ type: 'setText', node: 3, data }]));
});

test('거부한 묶음은 이전 revision을 보존하고 양쪽 처리기를 차단한다', () => {
  const { root, event, batches, reject } = fixture();
  const calls = [];
  const button = n => h('button', { onClick: () => calls.push(n) }, n);
  root.render(button(1));
  reject();
  assert.throws(() => root.render(button(2)), /묶음 거절/);
  event(1);
  assert.deepEqual(calls, []);
  assert.equal(batches.length, 1);
  assert.deepEqual(root.inspect().revision, ['1', '1']);
  assert.throws(root.unmount, /묶음 거절/);
});

for (const [name, element, error] of [
  ['두 루트', h(Fragment, null, h('p'), h('p')), /루트 요소/],
  ['텍스트 루트', '안녕', /루트 요소/],
  ['일반화 금지', h('article'), /요소/],
  ['모르는 속성', h('div', { tabIndex: 0 }), /속성/],
  ['모르는 이벤트', h('div', { onClick() {} }), /속성/],
  ['입력 외의 포커스', h('button', { onFocus() {} }), /속성/],
  ['문자열 포커스 처리기', h('input', { onFocus:'handler' }), /함수/],
  ['웹과 대소문자가 다른 전환 처리기', h('div', { onTransitionend() {} }), /속성/],
  ['문자열 전환 처리기', h('div', { onTransitionEnd:'handler' }), /함수/],
  ['잘못된 해제 처리기', h('input', { onBlur:true }), /함수/],
  ['잘못된 처리기', h('a', { onClick: true }), /함수/],
  ['불리언', h('input', { disabled: 'false' }), /불리언/],
  ['문자열', h('input', { value: 2 }), /문자열/],
  ['img 자식', h('img', null, '글자'), /자식/],
  ['input 자식', h('input', null, '글자'), /자식/],
]) {
  test(name + ' 오류에서 이전 문서를 교체하지 않는다', () => {
    const { root, batches } = fixture();
    root.render(h('div', null, '기존'));
    assert.throws(() => root.render(element), error);
    assert.equal(batches.length, 1);
    assert.equal(root.inspect().failed, true);
  });
}

test('이미 만들어진 main#app을 찾아 마운트하고 해제 뒤에 셸을 보존한다', async () => {
  const {createAppRoot} = await import('../src/document.mjs');
  let id = 101;
  let batch;
  let occupied = true;
  const nodes = new Map([[0,['#document',71]], [71,['HTML',24,8]], [24,['HEAD']], [8,['BODY',53]], [53,['MAIN']]]);
  const host = {
    onEvent() {},
    __internal: {
      readDocument(kind, key, i, attr) {
        if (kind === 8) return {value:id++};
        const [text,...children] = nodes.get(key);
        if (kind === 3) return {value: key === 53 && occupied ? 1 : children.length};
        if (kind === 4) return {value: children[i]};
        if (kind === 7 && key === 53 && attr === 'id') return {text:'app'};
        assert.equal(kind,1);
        return {text};
      },
      claimRenderer: () => ops => {
        batch = ops;
        return {documentRevision:1n,renderTreeRevision:1n};
      },
    },
  };
  assert.throws(() => createAppRoot(host), /비어 있는/);
  occupied = false;
  const app = createAppRoot(host);
  app.render(h('div'));
  assert.deepEqual(batch.map(op => op.type), ['createElement','append']);
  assert.deepEqual(batch.at(-1),{type:'append',parent:53,node:101});
  app.unmount();
  assert.deepEqual(batch,[{type:'remove',parent:53,node:101}]);
});

test('제어 입력은 조합 단계와 빈 문자열을 그대로 반영하고 버튼과 이벤트를 섞지 않는다', () => {
  const values = [];
  function App() {
    const [value, set] = useState('');
    return h('div', null, h('input',{type:'text',value,'aria-label':'검색',placeholder:'검색어',
      onChange(event) {
        assert.equal(event.target,event.currentTarget);
        values.push(event.target.value);
        set(event.target.value);
      }}), h('p', null, value || 'Ready'), h('button', {onClick:()=>set('')}, 'Clear'));
  }
  const {root,event,batches} = fixture();
  root.render(h(App));
  const samples = ['ㅎ','하','한','한ㄱ','한그','한글','한그','', "a'\\🙂\0"];
  for (const value of samples) {
    event(2,value);
    assert.deepEqual(batches.at(-1),[
      {type:'setAttribute',node:2,name:'value',value},
      {type:'setText',node:4,data:value || 'Ready'},
    ]);
  }
  const n = batches.length;
  event(2);
  event(5,'버튼에는 문자를 전달하지 않는다');
  assert.equal(batches.length,n);
  event(5);
  assert.equal(batches.at(-1)[0].value,'');
  assert.deepEqual(values,samples);
});

test('교체·해제된 입력과 비활성 입력은 이전 변경 처리기를 호출하지 않는다', () => {
  const {root,event} = fixture();
  const values = [];
  const input = (key,disabled) => h('input',{key,disabled,value:'',onChange:e=>values.push(e.target.value)});
  root.render(input('a',false));
  event(1,'a');
  root.render(input('a',true));
  event(1,'off');
  root.render(input('b',false));
  event(1,'old');
  event(2,'b');
  root.unmount();
  event(2,'gone');
  assert.deepEqual(values,['a','b']);
});

test('가상 목록은 겹치는 행 ID와 동적 높이를 유지하고 사라진 행의 클릭을 무시한다', async () => {
  const { VirtualList } = await import('../src/virtual-list.mjs');
  const {root,event,batches} = fixture();
  const clicked = [];
  const heights = Array(10000).fill(80);
  const render = values => root.render(h(VirtualList, {heights:values, overscan:1, renderRow:i=>
    h('button', {onClick:()=>clicked.push(i)}, String(i))}));
  render(heights);
  event(0,0,240);
  const first = root.inspect().targets;
  assert.equal(first.length,4);
  const unchanged = batches.length;
  for (const [top,height] of [[NaN,100],[0,0],[-5,2],[0,'1'],[0,Infinity],[0,240]]) event(0,top,height);
  assert.equal(batches.length,unchanged);
  event(0,160,240);
  const second = root.inspect().targets;
  assert.equal(second.length,5);
  assert.deepEqual(second.slice(0,3),first.slice(1));
  event(first[0]);
  event(first[2]);
  event(second.at(-1));
  assert.deepEqual(clicked,[2,5]);
  render(heights.with(2,160));
  assert.deepEqual(root.inspect().targets,second.slice(0,4));
  assert.ok(batches.at(-1).some(op=>op.name === 'style' && op.value === 'height:160px'));
  event(0,800000,240);
  event(root.inspect().targets.at(-1));
  assert.equal(clicked.at(-1),9999);
  render([70,50]);
  assert.equal(root.inspect().targets.length,2);
  render([]);
  assert.deepEqual(root.inspect().targets,[]);
  root.unmount();
  const n = batches.length;
  event(0,20,80);
  assert.equal(batches.length,n);
  assert.ok(batches.every(batch=>batch.length<=256));
});

test('문서의 높이와 화면 콜백은 div의 제한된 속성만 받는다', () => {
  for (const style of [{height:-1},{height:1.2},{height:'100px'},{height:0,color:'red'},{height:16_777_216}]) {
    assert.throws(()=>fixture().root.render(h('div',{style})),/정수 높이/);
  }
  assert.throws(()=>fixture().root.render(h('button',{onViewportChange:()=>{}})),/지원하지 않는 속성/);
  assert.throws(()=>fixture().root.render(h('div',{onViewportChange:123})),/함수/);
});

test('뒤로 가기는 명시한 버튼에만 붙이고 해제할 때 속성을 제거한다',()=>{
  const key='data-spinon-back';
  const {root,batches}=fixture();
  const button=value=>h('button',{[key]:value,onClick:()=>{}},'돌아가기');
  root.render(button('true'));
  assert.ok(batches.at(-1).some(op=>op.type==='setAttribute' && op.name===key && op.value==='true'));
  root.render(button(null));
  assert.ok(batches.at(-1).some(op=>op.type==='removeAttribute' && op.name===key));
  for (const value of [true,1,'false','']) assert.throws(()=>fixture().root.render(button(value)),/data-spinon-back/);
  assert.throws(()=>fixture().root.render(h('button',{[key]:'true'})),/onClick/);
  assert.throws(()=>fixture().root.render(h('div',{[key]:'true'})),/지원하지 않는 속성/);
});

test('사용자 속성의 상속과 삭제를 위한 최소 변경만 보낸다',()=>{
  const {root,batches}=fixture();
  const render=style=>root.render(h('div',{style}));
  const first={height:120,'--size':'2em','--Size':'1.5rem','--ink':'#aB12cD','--n':0,'--w':'50%'};
  render(first);
  const style=batches[0].find(op=>op.name==='style');
  assert.equal(style.value,'height:120px;--size:2em;--Size:1.5rem;--ink:#aB12cD;--n:0;--w:50%');
  render({...first});
  assert.equal(batches.length,1);
  render({'--size':null,'--ink':'','--n':-0.5});
  assert.deepEqual(batches[1],[{type:'setAttribute',node:1,name:'style',value:'--n:-0.5'}]);
  render({});
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:1,name:'style'}]);
  render(null);
  assert.equal(batches.length,3);
  render(Object.fromEntries(Array.from({length:64},(_,i)=>['--p'+i,i])));
  assert.equal(batches[3][0].value.split(';').length,64);
});

test('사용자 속성을 통한 추가 선언과 잘못된 값은 전체 커밋 전에 막는다',()=>{
  for(const style of [
    'color:red',[],false,{'--x;y':'1'},{'--x:':'1'},{'--ebkit-display':'1'},
    {'--xt-decoration-skip-ink':'1'},{'--shyph':'1'},{'--x\\61':'1'},{['--'+'a'.repeat(64)]:0},
    ...['1;--b:2','1 !important','var(--b)','1/*a*/px','url(http://example.invalid)','red',
        '1px\n','--','1e200',NaN,Infinity,16_777_216,{},[],false,Symbol()].map(v=>({'--n':v})),
    Object.fromEntries(Array.from({length:65},(_,i)=>['--p'+i,i])),
  ]) {
    const {root,batches}=fixture();
    assert.throws(()=>root.render(h('p',{style})),TypeError);
    assert.equal(batches.length,0);
  }
  const {root,batches}=fixture();
  root.render(h('p',{style:{'--x':1}}));
  assert.throws(()=>root.render(h('p',{style:{'--x':2,'--y':'!important'}})),TypeError);
  assert.equal(batches.length,1);
  assert.equal(root.inspect().failed,true);
});

// ResizeObserver에서 예약한 상태 변경은 React의 다음 마이크로태스크에서
// 일반 작업으로 등록된다. 같은 큐의 더 낮은 우선순위까지 진행한 뒤 검사한다.
async function afterRowUpdate() {
  await Promise.resolve();
  await new Promise(resolve => schedule(IdlePriority, () => { resolve(); }));
}

test('측정 중 앞뒤 빈 공간은 제외하고 키 교체와 해제 뒤의 콜백을 차단한다', async t => {
  const {VirtualList}=await import('../src/virtual-list.mjs');
  const registrations=[];
  let children;
  const wrappers=n=>Array.from({length:n+2},()=>({}));
  globalThis.document={getElementById(id) {
    assert.match(id,/^spinon-list-/);
    return {children};
  }};
  let reject=false;
  globalThis.ResizeObserver=class {
    nodes=[];
    closed=false;
    constructor(callback){this.callback=callback;registrations.push(this);}
    observe(node,options){
      assert.equal(options.box,'border-box');
      if(reject&&this.nodes.length)throw Error('등록 거부');
      this.nodes.push(node);
    }
    disconnect(){this.closed=true;}
    send(node,height){
      this.callback([{target:node,borderBoxSize:[{inlineSize:320,blockSize:height}]}]);
    }
  };
  t.after(()=>{delete globalThis.document;delete globalThis.ResizeObserver;});
  const {root,event,batches}=fixture();
  const heights=Array(100).fill(80);
  const list=(key,sizes=heights,measure=true)=>h(VirtualList,{heights:sizes,measure,
    itemKey:i=>key+i,overscan:0,renderRow:i=>h('button',{onClick(){}},String(i))});
  root.render(list('a'));
  children=wrappers(3);
  event(0,0,240);
  const first=registrations[0];
  assert.deepEqual(first.nodes,children.slice(1,-1));
  assert.ok(first.nodes.every((node,i)=>node===children[i+1]));
  first.send(children[0],500);
  first.send(children.at(-1),500);
  first.send(children[1],160);
  children=wrappers(2);
  await afterRowUpdate();
  assert.equal(root.inspect().targets.length,2);
  assert.ok(first.closed);
  const second=registrations.at(-1);
  assert.notEqual(first,second);
  assert.equal(second.nodes.length,2);
  assert.ok(second.nodes.every((node,i)=>node===children[i+1]));
  children=wrappers(3);
  root.render(list('b',heights.slice()));
  assert.equal(root.inspect().targets.length,3);
  assert.ok(second.closed);
  const third=registrations.at(-1);
  children=wrappers(3);
  const replaced=heights.slice();
  root.render(list('c',replaced));
  const fourth=registrations.at(-1);
  root.render(list('d',replaced));
  assert.ok(third.closed&&fourth.closed);
  const count=batches.length;
  for(const old of [first,second,third,fourth])old.send(old.nodes[0],240);
  await afterRowUpdate();
  assert.equal(batches.length,count);
  root.render(list('d',replaced,false));
  assert.ok(registrations.every(r=>r.closed));
  root.unmount();
  const stopped=batches.length;
  registrations.at(-1).send(children[1],500);
  await afterRowUpdate();
  assert.equal(batches.length,stopped);
  const other=fixture();
  reject=true;
  assert.throws(()=>other.root.render(h(VirtualList,{
    heights,measure:true,overscan:3,renderRow:()=>null
  })),/등록 거부/);
  assert.ok(registrations.at(-1).closed);
});

test('문단의 방향을 바꾸고 해제할 때 같은 노드를 사용한다',async()=>{
  const {root,batches}=fixture();
  const change=dir=>root.render(h('p',{dir},'글'));
  change('RTL');
  for(const dir of ['auto','rtl ','','ltr\n',true,1,{}]){
    const other=fixture();
    assert.throws(()=>other.root.render(h('div',{dir})),TypeError);
    assert.equal(other.batches.length,0);
  }
  for(const tag of ['span','img','a','button','input','ul','li']){
    assert.throws(()=>fixture().root.render(h(tag,{dir:'rtl'})),/지원하지 않는 속성/);
  }
  const initial=batches[0].find(op=>op.name==='dir');
  assert.equal(initial.value,'RTL');
  change('ltr');
  assert.deepEqual(batches[1],[{...initial,value:'ltr'}]);
  change(null);
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:initial.node,name:'dir'}]);
  await root.unmount();
});

test('로컬 안내문은 별도 자식 없이 문자열과 높이만 한 번에 반영한다', () => {
  const { root, batches } = fixture();
  const page = text => h('div', null, h(LocalWebView, { title: '제목', text }));
  root.render(page('<b>내용</b>'));
  assert.equal(batches.length, 1);
  const first = batches[0].filter(op => op.type === 'setAttribute');
  assert.equal(first.length, 2);
  const data = first.find(op => op.name === 'data-spinon-local-page');
  assert.equal(first.find(op => op.name === 'style').value, 'height:144px');
  assert.deepEqual(JSON.parse(data.value), ['제목', '<b>내용</b>']);
  assert.equal(batches[0].some(op => op.type === 'createText'), false);
  root.render(page('두 번째'));
  assert.deepEqual(batches[1], [{ ...data, value: JSON.stringify(['제목','두 번째']) }]);
  root.render(h('div'));
  assert.ok(batches[2].some(op => op.type === 'remove' && op.node === data.node));
});

test('로컬 안내문의 경계, 중복, 외부 입력과 임의 속성은 발행 전에 판별한다', () => {
  const valid = { title: '🌐'.repeat(48), text: '가'.repeat(4096) };
  for (const height of [96,1024]) assert.equal(LocalWebView({ ...valid, height }).type, 'div');
  for (const extra of [
    { title: valid.title+'x' }, { text: valid.text+'x' }, { title: null }, { text: 23 },
    { title: ' ' }, { text: ' ' }, { title: '\udfff' }, { text: '\0' }, { text: 'a\r' },
    { height: 95 }, { height: 1025 }, { height: 100.5 }, { height: Infinity },
    { html: 'a' }, { src: 'https://example.invalid' }, { children: 'a' }, { onClick() {} },
  ]) assert.throws(() => LocalWebView({ ...valid, ...extra }));
  const { root, batches } = fixture();
  assert.throws(() => root.render(h('div', null, h(LocalWebView, valid), h(LocalWebView, valid))), /하나만/);
  assert.equal(batches.length, 0);
});

test('웹의 빈 sandbox와 텍스트 문맥에서 태그와 문자 참조를 구별한다', () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'window');
  try {
    Object.defineProperty(globalThis, 'window', { configurable: true, value: {} });
    const el = LocalWebView({ title: '</h1><script>', text: '&lt;<img src=x>' });
    assert.equal(el.type, 'iframe');
    assert.equal(el.props.sandbox, '');
    assert.equal(el.props.src, undefined);
    assert.match(el.props.srcDoc, /default-src 'none'/);
    assert.doesNotMatch(el.props.srcDoc, /<script|<img/);
    assert.ok(el.props.srcDoc.includes('&lt;/h1&gt;&lt;script&gt;</h1>&amp;lt;&lt;img src=x&gt;'));
  } finally {
    if (original) Object.defineProperty(globalThis, 'window', original);
    else delete globalThis.window;
  }
});

test('사용자 데이터는 문자열만 전달하고 도구와 플랫폼의 예약 속성은 구분한다',()=>{
  const {root,batches}=fixture();
  const show=value=>root.render(h('p',{'data-user-id':value,'data-note':undefined},'자료'));
  show('처음');
  const op=batches[0].find(v=>v.name==='data-user-id');
  assert.equal(op.value,'처음');
  assert.ok(!batches[0].some(v=>v.name==='data-note'));
  show('');
  assert.deepEqual(batches[1],[{...op,value:''}]);
  show(null);
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  root.unmount();
  for(const key of ['data-spinon-source','data-spinon-back','data-spinon-local-page','data-spinon-viewport',
    'data-spinon-diagnostic','data-','data-A','data-x y','data-한글','data-'+'x'.repeat(1020)]){
    const f=fixture();
    assert.throws(()=>f.root.render(h('p',{[key]:'1'})),TypeError,key);
    assert.deepEqual(f.batches,[]);
  }
  for(const value of [1,true,{},Symbol()]){
    assert.throws(()=>fixture().root.render(h('li',{'data-note':value})),TypeError);
  }
});

test('읽기 전용 입력은 선택 가능한 같은 노드에서 이전 변경을 차단하고 최신 처리기를 복구한다',()=>{
  const {root,batches,event}=fixture();
  const values=[];
  const show=(key,props)=>root.render(h('input',{type:'text',value:'A💙한',...props,
    onChange:e=>values.push(key+e.target.value)}));
  show('a',{});
  event(1,'1');
  show('b',{readOnly:true});
  assert.deepEqual(batches.at(-1),[{type:'setAttribute',node:1,name:'readonly',value:''}]);
  event(1,'2');
  show('c',{readonly:false,disabled:true});
  event(1,'3');
  show('d',{readonly:true});
  event(1,'4');
  show('e',{readOnly:null});
  assert.deepEqual(batches.at(-1),[{type:'removeAttribute',node:1,name:'readonly'}]);
  event(1,'5');
  root.unmount();
  assert.deepEqual(values,['a1','e5']);
  for(const [tag,props] of [['input',{readonly:true,readOnly:false}],['input',{readonly:false,readOnly:true}],
    ['button',{readOnly:true}],['div',{readonly:true}],
    ...['',1,'false',{},Symbol()].map(readOnly=>['input',{readOnly}])]){
    const f=fixture();
    assert.throws(()=>f.root.render(h(tag,props)),TypeError);
    assert.deepEqual(f.batches,[]);
  }
});

test('필수 입력은 편집과 별개로 속성만 바꾸고 문자열을 거부한다',()=>{
  const {root,batches,event}=fixture();
  const values=[];
  const show=required=>root.render(h('input',{required,onChange:e=>values.push(e.target.value)}));
  show(true);
  const op={type:'setAttribute',node:1,name:'required',value:''};
  assert.ok(batches[0].some(v=>v.name==='required'&&v.value===''));
  event(1,'1');
  for(const value of [false,null,undefined]){
    show(value);
    assert.deepEqual(batches.at(-1),[{type:'removeAttribute',node:1,name:'required'}]);
    show(true);
    assert.deepEqual(batches.at(-1),[op]);
  }
  event(1,'2');
  assert.deepEqual(values,['1','2']);
  root.unmount();
  for(const [tag,required] of [['button',true],['p',false],...['','false','true',1,{}].map(v=>['input',v])]){
    const f=fixture();
    assert.throws(()=>f.root.render(h(tag,{required})),TypeError);
    assert.deepEqual(f.batches,[]);
  }
});

test('입력 길이 제한은 앱 값과 독립적으로 변경하고 잘못된 한도는 커밋 전에 거부한다',()=>{
  const {root,batches}=fixture();
  const show=props=>root.render(h('input',{value:'a💙b',...props}));
  show({maxLength:0});
  const op=batches[0].find(v=>v.name==='maxlength');
  assert.equal(op.value,'0');
  assert.equal(batches[0].find(v=>v.name==='value').value,'a💙b');
  for(const limit of [1,'002',2147483647]){
    show({maxlength:limit});
    assert.deepEqual(batches.at(-1),[{...op,value:String(limit)}]);
  }
  show({maxLength:null});
  assert.deepEqual(batches.at(-1),[{type:'removeAttribute',node:op.node,name:'maxlength'}]);
  root.unmount();
  for(const [tag,props] of [['input',{maxlength:1,maxLength:1}],['div',{maxLength:2}],
    ...['',' 2','3a','-0','2.0','1e2',{},false,-1,0.1,NaN,Infinity,1n,2147483648,'4294967296'].map(maxLength=>['input',{maxLength}])]){
    const f=fixture();
    assert.throws(()=>f.root.render(h(tag,props)),TypeError);
    assert.deepEqual(f.batches,[]);
  }
});

test('입력 모드만 바꿔도 같은 한 줄 입력과 문자열 값을 유지한다',()=>{
  const {root,batches}=fixture();
  const show=attrs=>root.render(h('input',{type:'text',value:'A73',...attrs}));
  show({inputMode:'NUMERIC'});
  const op=batches[0].find(v=>v.name==='inputmode');
  assert.equal(op.value,'NUMERIC');
  for(const mode of ['decimal','tel','email','url','search','text']){
    show({inputmode:mode});
    assert.deepEqual(batches.at(-1),[{...op,value:mode}]);
  }
  show({inputMode:null});
  assert.deepEqual(batches.at(-1),[{type:'removeAttribute',node:op.node,name:op.name}]);
  root.unmount();
  for(const [tag,props] of [['input',{inputmode:'text',inputMode:'text'}],['div',{inputmode:'text'}],
    ...[false,123,{},'none','', ' email','ſearch','tel '].map(inputMode=>['input',{inputMode}])]){
    const f=fixture();
    assert.throws(()=>f.root.render(h(tag,props)),TypeError);
    assert.deepEqual(f.batches,[]);
  }
});

test('입력과 버튼의 name은 대소문자와 빈 문자열을 보존하고 속성만 갱신한다',()=>{
  for(const tag of ['input','button']){
    const {root,batches}=fixture();
    const show=name=>root.render(h(tag,{name}));
    show('한 글');
    const op=batches[0].find(v=>v.name==='name');
    assert.equal(op.value,'한 글');
    for(const value of ['Name','name','']){
      show(value);
      assert.deepEqual(batches.at(-1),[{...op,value}]);
    }
    show(null);
    assert.deepEqual(batches.at(-1),[{type:'removeAttribute',node:op.node,name:'name'}]);
    root.unmount();
  }
  for(const [tag,name] of [['div','key'],['input',0],['button',true],['input',{}]]){
    const {root,batches}=fixture();
    assert.throws(()=>root.render(h(tag,{name})),TypeError);
    assert.deepEqual(batches,[]);
  }
});

test('Enter 키 표시만 바꿀 때 검색 모드와 입력값을 건드리지 않는다',()=>{
  const {root,batches}=fixture();
  const show=attrs=>root.render(h('input',{type:'text',value:'A73',inputMode:'search',...attrs}));
  show({enterKeyHint:'DONE'});
  const op=batches[0].find(v=>v.name==='enterkeyhint');
  assert.equal(op.value,'DONE');
  assert.ok(batches[0].some(v=>v.name==='inputmode'&&v.value==='search'&&v.node===op.node));
  for(const hint of ['go','next','previous','search','send','enter']){
    show({enterkeyhint:hint});
    assert.deepEqual(batches.at(-1),[{...op,value:hint}]);
  }
  show({enterKeyHint:null});
  assert.deepEqual(batches.at(-1),[{type:'removeAttribute',node:op.node,name:op.name}]);
  root.unmount();
  for(const [tag,props] of [
    ['input',{enterkeyhint:'go',enterKeyHint:'next'}],['div',{enterkeyhint:'go'}],
    ...[false,123,{},'return','', ' enter','ſend','Go ', 'go\n'].map(enterKeyHint=>['input',{enterKeyHint}]),
  ]){
    const f=fixture();
    assert.throws(()=>f.root.render(h(tag,props)),TypeError);
    assert.deepEqual(f.batches,[]);
  }
});

test('숫자 호출과 제출 화면에서 온 링크 이벤트를 구분한다',async()=>{
  const {root,event:dispatch}=fixture();
  const calls=[],receive=(...args)=>calls.push(args);
  root.render(h('a',{href:'/',onClick:receive},'링크'));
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
  const show=value=>root.render(h('button',{'aria-labelledby':value},'확인'));
  show('before after');
  const op=batches[0].find(v=>v.name==='aria-labelledby');
  assert.equal(op.value,'before after');
  show('after before');
  assert.deepEqual(batches[1],[{...op,value:'after before'}]);
  show(null);
  assert.deepEqual(batches[2],[{type:'removeAttribute',node:op.node,name:op.name}]);
  await root.unmount();
});

test('참조는 문자열만 받고 미지원 ARIA 이름을 열지 않는다',()=>{
  for(const tag of ['button','a','img','input','ul','li','span']){
    const {root,batches}=fixture();
    root.render(h(tag,{'aria-labelledby':'외부'}));
    assert.equal(batches[0].find(v=>v.name==='aria-labelledby').value,'외부');
    root.unmount();
    assert.throws(()=>fixture().root.render(h(tag,{'aria-labelledby':1})),TypeError);
    assert.throws(()=>fixture().root.render(h(tag,{'aria-label-other':'값'})),TypeError);
  }
});

test('한 줄 편집은 원래 이벤트를 전달하고 이전 호스트의 값 전달 방식도 유지한다',async()=>{
  const {root,event:dispatch}=fixture();
  const seen=[];
  const receive=e=>seen.push(e);
  root.render(h('input',{value:'',onChange:receive}));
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

test('포커스와 해제는 읽기 전용에도 오며 변경·비활성·제거 후에는 현재 처리기만 쓴다',()=>{
  const {root,batches,event}=fixture();
  const seen=[];
  const draw=(name,disabled=false)=>root.render(h('input',{
    readOnly:true,disabled,onChange:()=>seen.push('input'),
    onFocus:e=>seen.push([name,e]),onBlur:e=>seen.push([name,e]),
  }));
  const enter={type:'focus'},leave={type:'blur'};
  draw('이전');
  draw('새 처리기');
  assert.equal(batches.length,1);
  assert.ok(batches[0].every(op=>!['onFocus','onBlur'].includes(op.name)));
  event(1,undefined,undefined,enter);
  event(1,'무시');
  event(1,undefined,undefined,leave);
  event(1,undefined,undefined,{type:'focusin'});
  event(2,undefined,undefined,enter);
  draw('잠금',true);
  event(1,undefined,undefined,enter);
  root.unmount();
  event(1,undefined,undefined,leave);
  assert.deepEqual(seen,[['새 처리기',enter],['새 처리기',leave]]);
  assert.equal(seen[0][1],enter);
});

test('이미지 크기는 속성 원문을 유지하고 같은 노드에서 바꾸거나 제거한다',()=>{
  const {root,batches}=fixture();
  root.render(h('img',{width:72,height:'30'}));
  assert.deepEqual(batches[0].filter(op=>op.type==='setAttribute'),[
    {type:'setAttribute',node:1,name:'width',value:'72'},
    {type:'setAttribute',node:1,name:'height',value:'30'},
  ]);
  root.render(h('img',{width:'72',height:30}));
  assert.equal(batches.length,1);
  root.render(h('img',{width:'37.5%',height:null}));
  assert.deepEqual(batches[1].filter(op=>op.type==='removeAttribute'),[
    {type:'removeAttribute',node:1,name:'height'},
  ]);
  assert.deepEqual(batches[1].filter(op=>op.type==='setAttribute'),[
    {type:'setAttribute',node:1,name:'width',value:'37.5%'},
  ]);
  for(const value of [false,{},[],Infinity,NaN]){
    const f=fixture();
    assert.throws(()=>f.root.render(h('img',{width:value})),TypeError);
    assert.equal(f.batches.length,0);
  }
  assert.throws(()=>fixture().root.render(h('div',{width:'72'})),/지원하지 않는 속성/);
});

test('링크의 관계 문자열을 원문 그대로 보내고 같은 노드에서 변경·제거한다', () => {
  const {root,batches} = fixture();
  for (const rel of [' 링크  링크 ','opener',null]) root.render(h('a',{href:'/visit',rel},'안내'));
  const changes = batches.map(ops=>ops.filter(op=>op.name==='rel'));
  const id = batches[0].find(op=>op.type==='createElement'&&op.name==='a').id;
  assert.deepEqual(changes,[
    [{type:'setAttribute',node:id,name:'rel',value:' 링크  링크 '}],
    [{type:'setAttribute',node:id,name:'rel',value:'opener'}],
    [{type:'removeAttribute',node:id,name:'rel'}],
  ]);
  assert.ok(batches.slice(1).every(ops=>ops.length===1));
});

test('전환 처리기는 모든 요소에서 받고 끝난 알림을 지우며 입력 대상으로 세지 않는다',()=>{
  const {root,batches,event}=fixture();
  const seen=[];
  function Notice() {
    const [open,show]=useState(true);
    return h('div',{onTransitionRun:e=>seen.push(['div',e.type])},
      open?h('p',{onTransitionEnd:e=>{seen.push(['p',e.propertyName]);show(false);}},'알림'):null,
      h('button',{disabled:true,onTransitionCancel:e=>seen.push(['button',e.type])},'단추'));
  }
  root.render(h(Notice));
  assert.deepEqual(root.inspect().targets,[]);
  assert.ok(batches[0].every(op=>!op.name?.startsWith('on')));
  const {node}=batches[0].find(op=>op.type==='append'&&op.parent===2)??{node:0};
  assert.ok(node);
  event(1,undefined,undefined,{type:'transitionrun'});
  event(1,undefined,undefined,{type:'transitionend',propertyName:'width'});
  event(2,undefined,undefined,{type:'transitionend',propertyName:'opacity'});
  assert.deepEqual(batches[1],[{type:'remove',parent:1,node:2}]);
  // 지운 뒤에 늦게 온 이벤트는 이전 처리기에 전달하지 않는다.
  event(2,undefined,undefined,{type:'transitionend',propertyName:'opacity'});
  event(4,undefined,undefined,{type:'transitioncancel'});
  assert.deepEqual(seen,[['div','transitionrun'],['p','opacity'],['button','transitioncancel']]);
});
