import assert from 'node:assert/strict';
import test from 'node:test';
import { createElement as h, useState, Fragment } from 'react';
import { createDocumentRoot } from '../src/document.mjs';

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
