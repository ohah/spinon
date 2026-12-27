import assert from 'node:assert/strict';
import test from 'node:test';
import { ruleTable, explainRules } from '../src/css-rules.mjs';
import { parseWebTree } from '../src/tree.mjs';
import { publish, query } from '../src/session.mjs';

const node = {computed:{color:[1,1,1,1],fontSize:24,opacity:1}};
const resolve = (css,count,mask) => explainRules(ruleTable(css),[count,mask],node);
const css = 'p{font-size:14px}\n#private{font-size:13px}\n.a{font-size:16px!important}\np{font-size:24px!important}\n.a{font-size:24px!important}';

test('선택자 일치, 중요도, 명시도, 작성 순서와 32번째 규칙을 구분한다',()=>{
  const list = resolve(css,5,29);
  assert.deepEqual(list.map(x=>x.reason??x.status),['importance','unmatched','order','specificity','winner']);
  assert.equal(list.at(-1).column,4);
  assert.equal(list.at(-1).line,5);
  assert.equal(list.at(-1).important,true);
  assert.equal(JSON.stringify(list).includes('private'),false);
  const rules = 'p{color:#ffffff}'.repeat(32);
  assert.equal(resolve(rules,32,2**31).at(-1).status,'winner');
  assert.equal(resolve(rules+'p{}',33,0),undefined);
  assert.deepEqual(resolve('p,a{font-size:12px;font-size:24px}',1,1).map(x=>x.status),['overridden','winner']);
});

test('해석이 모호하거나 계산값·규칙 수가 다르면 우선순위를 표시하지 않는다',()=>{
  for (const input of ['p {','@media all {p{font-size:24px}}','p .a{}','p,.a{font-size:24px}',
    'p{font-size:24px; font:13px serif}','p{font-size:24px;all:unset}','p{font-size:24px;color:blue;animation:none}',
    'p{font-size:12px}','p{font-size:24px;font-size:var(--a)}','p{opacity:1.5}','p{color:#112233}']) {
    assert.equal(resolve(input,1,1),undefined,input);
  }
  assert.equal(resolve(css,4,15),undefined);
  assert.equal(resolve(css,5,0),undefined);
  assert.equal(explainRules(ruleTable(css),[5,29],{}),undefined);
});

test('기기에서 읽은 규칙 번호를 검증하고 CSS 교체와 일반 세션에서 원문과 비트 집합을 숨긴다',t=>{
  const details = [null,24,null,'block','border-box','static',1,null,null,null,null,null];
  const tree = bits => parseWebTree([1,[400,800],[0,0],[[1,0,'main',false,null],
    [2,1,'p',false,null,null,[...details,bits]]],2]);
  for (const bad of [[],[5,32],[5,-1],[33,1],[0,0],[1,'1'],[3,2.5],[1,1,1]]) assert.equal(tree(bad),null);
  for (const pick of [true,false]) {
    let session;
    const dev = publish({platform:'web',id:'local'},'web',e=>{session=e.session;},process.cwd(),pick);
    t.after(()=>dev.close());
    const inspect = () => query('inspect',{session});
    dev.build({files:[{}]},null,css);
    dev.document(tree([5,29]));
    const data = inspect();
    assert.equal(data.nodes[1].declarations?.length,pick?5:undefined);
    assert.doesNotMatch(JSON.stringify(data),/private|ruleMatch|24px/);
    dev.build({files:[{}]},null,css.replaceAll('24px','22px'));
    assert.throws(inspect,{code:'STALE'});
    dev.document(tree([5,29]));
    assert.equal(inspect().nodes[1].declarations,undefined);
  }
});
