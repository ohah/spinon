import assert from 'node:assert/strict';
import test from 'node:test';
import { ruleTable, explainRules, inheritedRules, specificity } from '../src/css-rules.mjs';
import { parseWebTree } from '../src/tree.mjs';
import { publish, query } from '../src/session.mjs';

test('입력 상태는 의사 클래스 한 개의 명시도를 사용하며 잘못된 확장 이름은 거부한다',()=>{
  for(const state of [':focus', ':focus-visible', ':focus-within', ':FOCUS-WITHIN',
    ':read-write', ':READ-ONLY', ':placeholder-shown', ':enabled', ':disabled', ':active', ':ACTIVE']){
    assert.equal(specificity('input'+state),257);
    assert.equal(specificity('.page'+state+' .inside'),768);
    assert.equal(specificity('#a'+state+' ~ .marker'),65536+512);
    assert.equal(specificity(':where('+state+')'),0);
    for(const suffix of ['-extra','()','0','_'])assert.equal(specificity(state+suffix),null);
  }
});

test('조건에 맞는 형제의 순번에는 조건 목록에서 가장 높은 명시도만 더한다',()=>{
  for(const [selector,weight] of [
    ['div:nth-child(2 of .pick, #absent)',65793],
    ['div:nth-last-child(2 of .pick)',513],
    ['div:nth-child(odd of :where(.pick))',257],
    [':NTH-LAST-CHILD( -n + 2\tOF\n.pick, a > p.pick )',514],
    [':nth-child(even of :not(.no), .x.y)',768],
    [':nth-child(n of :nth-child(1 of #x))',66048],
    [':where(:nth-child(1 of #x))',0],
    [':nth-child(1 of *)',256],
  ]){
    assert.equal(specificity(selector),weight,selector);
    assert.equal(ruleTable(selector+'{font-size:24px}').entries[0].weight,weight);
  }
  const css='div:nth-child(2 of .pick, #absent){font-size:24px}#b{font-size:18px}';
  assert.deepEqual(resolve(css,2,3).map(e=>e.reason??e.status),['winner','specificity']);
  for(const s of [':nth-of-type(2 of .x)',':nth-last-of-type(2 of .x)',':nth-child(1 of )',
    ':nth-child(1of .x)',':nth-child(odd of > p)',':nth-child(2 of .x,)',':nth-child(2 of .x,,a)',
    ':nth-child(n of .x',':nth-child(n of :where())',':nth-child(2 of .x)extra',
    ':nth-child(2 of '+'.x'.repeat(128)+')',':nth-child(2 of '.repeat(5)+'p'+')'.repeat(5)]){
    assert.equal(specificity(s),null,s);
    assert.equal(ruleTable(s+'{font-size:24px}'),null,s);
  }
});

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

test('조합·결합자·속성·구조 조건과 함수형 의사 클래스의 명시도를 분리한다',()=>{
  const result=(first,last)=>resolve(first+'{font-size:18px}'+last+'{font-size:24px}',2,3);
  for (const [first,last] of [
    ['p + p ~ div > p','[data-row="x"]'],['main .row','p:first-child:last-child'],
    ['div.title','.panel>.title'],['.panel>p.title','#page'],
    ['#page', 'div:is(.panel,#absent)'],['.title',':not(#different, .foo)'],
    [':where(#app) .title','p.title'],['div *','div > p'],
    ['.a'.repeat(127),'#root'],['.a:not(.b)',':is(#app, .row):where(#app)'],
  ]) {
    assert.deepEqual(result(first,last)?.map(x=>x.reason??x.status),['specificity','winner'],first);
  }
  for (const [first,last] of [['p.a','span[name]'],
    ['div > p:first-child','div p:nth-child(1)'],['.a','.c, .d'],
    ['#app',':is(.x,:not(#not))'],[':where(#app) *','*']]) {
    assert.equal(result(first,last)?.[0].reason,'order',first);
  }
});

test('어느 항목이 일치했는지 모르는 목록과 문법 범위·깊이 밖의 입력은 생략한다',()=>{
  for (const selector of ['.a,#b', '.a, p.title', 'a:where(#x), #b', 'a>','p>.a>.b+~b',
    'p>.x,','p,,a','p::before','[a~=b]',':has(> .b)',':nth-child(2.0n)',':hover','p .1invalid',
    'a:where()', 'a:where(,p)', ':where(:not(:is(:where(:is(p)))))', '.a'.repeat(129),
    '.a\u00a0.b','.a/**/.b','|p','a:b(1)', 'p#',':is(*,.a#)','.a > + p']) {
    assert.equal(resolve(selector+'{font-size:24px}',1,1),undefined,selector);
  }
});

test('같은 종류의 순번과 앞뒤 위치는 각각 의사 클래스 한 개로 계산한다',()=>{
  for (const name of ['first-of-type','last-of-type','only-of-type',
    'nth-of-type(odd)','nth-last-of-type( Even )','NTH-CHILD(-n + 2)','nth-child(+2n - 2)',
    'nth-last-child(0)','nth-of-type( +03 )','nth-of-type(2n+1)','nth-last-child(n-3)',
    'nth-child( -2N\t+\n12 )','nth-child(-1)','nth-last-child(0n)','nth-child(999999n-999999)']){
    const css='p.a{font-size:16px}p:'+name+'{font-size:24px}';
    assert.deepEqual(resolve(css,2,3)?.map(x=>x.reason??x.status),['order','winner'],name);
    assert.equal(ruleTable('p:where(:'+name+'){color:#ffffff}')?.entries[0].weight,1);
    assert.equal(ruleTable(':not(:'+name+', .a.b){color:#ffffff}')?.entries[0].weight,512);
  }
  for(const arg of ['','-','n+','n--1','--n','n 1','2 n','+ n','- n','n + -1','n++2','-+1',
    'odd+1','2n of .item','n-1.5','n/**/+2','1000000','999999n+1000000','2e3','1,2','n(1)']){
    assert.equal(ruleTable('p:nth-last-of-type('+arg+'){font-size:24px}'),null,arg);
  }
  for(const name of ['first-of-typex','last-of-type()','nth-of-type','nth-child (2)','nth-child(1)x'])
    assert.equal(ruleTable('p:'+name+'{color:#ffffff}'),null,name);
});

test('상속 출처는 같은 계산값을 가진 조상 경로에서 가장 가까운 직접 선언으로 제한한다',()=>{
  const sheet='main{color:#ffffff!important;font-size:24px} div{font-size:24px} .other{color:#777777}';
  const row=(id,tag,mask)=>({node:id,parent:id-1,tag,computed:node.computed,ruleMatch:[3,mask]});
  const data=[row(1,'main',1),row(2,'div',2),row(3,'p',0),row(4,'span',0)];
  const trace=(change,source=sheet)=>{
    const tree=structuredClone(data);
    change?.(tree);
    return inheritedRules(ruleTable(source),tree.at(-1),tree)?.map(x=>[x.property,x.from,x.depth]);
  };
  assert.deepEqual(trace(),[['font-size',2,2],['color',1,3]]);
  assert.deepEqual(trace(t=>t[1].ruleMatch[1]|=4),[['font-size',2,2]]);
  assert.deepEqual(trace(t=>t[3].ruleMatch[1]|=2),[['color',1,3]]);
  assert.deepEqual(trace(t=>t[2].computed={...node.computed,fontSize:12}),[['color',1,3]]);
  assert.deepEqual(trace(null,sheet.replace('24px','var(--size)')),[['color',1,3]]);
  for (const change of [
    t=>delete t[2].ruleMatch,t=>delete t[2].computed,t=>t[2].ruleMatch[0]=4,
    t=>t[2].parent=44,t=>t[2].tag='button',t=>t[2].tag='a',t=>t[3].ruleMatch[1]=1,
  ]) assert.equal(trace(change),undefined);
});

test('선택한 요소에만 상속 위치를 표시하고 조상과 이웃의 규칙 비트는 폐기한다',t=>{
  const detail=[null,24,[1,1,1,1],'block','border-box','static',1,null,null,null,null,null];
  const row=(id,parent,tag,mask)=>[id,parent,tag,false,null,null,[...detail,[2,mask]]];
  const packet=[1,[400,800],[0,0],[row(1,0,'main',0),row(2,1,'div',1),row(3,2,'p',2),row(4,2,'p',0)],4];
  for (const pick of [false,true]) {
    let session;
    const dev=publish({platform:'web',id:'local'},'web',e=>{session=e.session;},process.cwd(),pick);
    t.after(()=>dev.close());
    dev.build({files:[{}]},null,'#private{color:#ffffff} .other{font-size:24px}');
    dev.document(parseWebTree(packet));
    const data=query('inspect',{session});
    assert.deepEqual(data.nodes.filter(n=>n.inherited).map(n=>n.node),pick?[4]:[]);
    if (pick) assert.deepEqual(data.nodes[3].inherited,[{file:'App.css',property:'color',line:1,
      column:10,important:false,from:2,depth:1}]);
    assert.doesNotMatch(JSON.stringify(data),/private|other|ruleMatch|#ffffff/);
  }
});

test('꺼진 조건과 선택자 불일치를 구분하고 잘못된 미디어 비트를 차단한다',()=>{
  const source='p{font-size:24px}\n@media (min-width: 400px) { p{font-size:22px!important} @media (max-height:2px){.a{font-size:20px}} }';
  const table=ruleTable(source);
  const describe=bits=>explainRules(table,bits,node)?.map(e=>e.status);
  assert.deepEqual(describe([3,1,6]),['winner','inactive','inactive']);
  assert.deepEqual(describe([3,1,4]),['winner','unmatched','inactive']);
  assert.deepEqual(describe([3,1,0]),['winner','unmatched','unmatched']);
  for(const match of [[3,1],[3,1,3],[3,1,8],[3,1,1],[3,3,6]]) assert.equal(describe(match),undefined);
  assert.equal(explainRules(ruleTable('p{font-size:24px}'),[1,1,0],node),undefined);
  const css='p{font-size:24px}'.repeat(31)+'@media(max-width: 10px){p{font-size:14px}}';
  const last=explainRules(ruleTable(css),[32,1,2**31],node);
  assert.equal(last.at(-1).status,'inactive');
  const details=[null,24,null,'block','border-box','static',1,null,null,null,null,null];
  const tree=bits=>parseWebTree([1,[400,800],[0,0],[[1,0,'main',false,null,null,[...details,bits]]],1]);
  assert.deepEqual(tree([32,1,2**31]).nodes[0].ruleMatch,[32,1,2**31]);
  for(const invalid of [[3,1,1],[3,1,8],[1,0,-1],[32,2**31,2**31],[1,1,null],[1,0,.5]]) {
    assert.equal(tree(invalid),null);
  }
});

test('다른 조건의 조상과 과도한 중첩·해석하지 않는 조건은 생략한다',()=>{
  const sheet='div{font-size:24px}@media (max-width:1px){p{font-size:18px}}';
  const table=ruleTable(sheet);
  const source={node:1,parent:0,tag:'div',ruleMatch:[2,1,2],computed:node.computed};
  const selected={node:2,parent:1,tag:'p',ruleMatch:[2,0,2],computed:node.computed};
  const read=()=>inheritedRules(table,selected,[source,selected]);
  assert.equal(read()[0].line,1);
  source.ruleMatch=[2,1,0];
  assert.equal(read(),undefined);
  for (const query of ['all','(width > 40px)','(max-height:3em)','print','(min-width: -1px)']) {
    assert.equal(ruleTable('@media '+query+' {p{font-size:24px}}'),null);
  }
  const nest=n=>'@media (min-height:1px){'.repeat(n)+'p{font-size:24px}'+'}'.repeat(n);
  assert.equal(ruleTable(nest(4)).count,1);
  assert.equal(ruleTable(nest(5)),null);
  assert.equal(ruleTable(nest(1).repeat(33)),null);
});
