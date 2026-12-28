import test from 'node:test';
import assert from 'node:assert/strict';
import {cssAnalysis} from '../src/css-analysis.mjs';
import {digest} from '../src/graph-files.mjs';

test('규칙 위치, 계층, 조건과 클래스 이스케이프를 유지한다',()=>{
  const input='@layer reset, app;\r\n@layer app {\n  @media (width >= 40rem) {\n    .sm\\:p-6:hover > div, #app {padding:calc(var(--space)*6)}\n  }\n}';
  const r=cssAnalysis(input);
  assert.equal(r.status,'parsed');
  assert.equal(r.sourceSha256,digest(input));
  assert.deepEqual(r.rules.map(v=>[v.type,v.parent,v.line,v.column]),[
    ['layer-statement',null,1,1],['layer-block',null,2,1],['media',1,3,3],['style',2,4,5],
  ]);
  assert.deepEqual(r.rules[0].layers,[['reset'],['app']]);
  assert.deepEqual(r.rules[1].layer,['app']);
  assert.equal(r.rules[2].query.mediaQueries[0].condition.value.name,'width');
  const {selectors,declarations}=r.rules[3];
  assert.deepEqual(selectors[0].map(v=>v.type),['class','pseudo-class','combinator','type']);
  assert.equal(selectors[0][0].name,'sm:p-6');
  assert.equal(selectors[1][0].name,'app');
  assert.deepEqual(declarations,[{property:'padding',kind:'unparsed',important:false,
    references:[{name:'--space',fallback:false}]}]);
});

test('동일 선택자, 중복 선언, 중요 선언과 중첩 fallback을 구분한다',()=>{
  const input='.a{--v:"var(--no)" /* var(--fake) */;color:var(--A,var(--b, red));width:2px!important;width:4px;width:3rem}.a{display:flex;align-items:center;-webkit-transform:scale(0);order:2}';
  const r=cssAnalysis(input);
  assert.equal(r.rules.length,2);
  assert.equal(r.declarations,9);
  const [a,b]=r.rules.map(v=>v.declarations);
  assert.equal(a[0].kind,'custom');
  assert.ok(!a[0].references);
  assert.deepEqual(a[1].references,[{name:'--A',fallback:true},{name:'--b',fallback:true}]);
  assert.deepEqual(a.slice(2).map(d=>[d.length.value,d.length.unit,d.important]),
    [[4,'px',false],[3,'rem',false],[2,'px',true]]);
  assert.deepEqual(b[0].display,{outside:'block',inside:'flex',listItem:false});
  assert.equal(b[1].alignment.value,'center');
  assert.deepEqual(b[2].prefixes,['webkit']);
  assert.equal(b[3].value,2);
});

test('정의, 중첩, 불투명 규칙과 모르는 속성은 선언 성공으로 바꾸지 않는다',()=>{
  const r=cssAnalysis('@property --brand{syntax:"*";inherits:false} @supports(display:grid){.a{& .b{unsupported-name:1;color:#abcdef}}} @other x{}');
  assert.equal(r.status,'partial');
  assert.equal(r.rules[0].inherits,false);
  assert.equal(r.rules[1].condition.propertyId.property,'display');
  assert.equal(r.rules[3].parent,2);
  assert.equal(r.rules[3].declarations[0].kind,'unknown');
  assert.deepEqual(r.rules[3].declarations[1].rgba,[171,205,239,1]);
  assert.equal(r.rules[4].opaque,true);
  assert.equal(r.warnings[0].type,'AtRuleInvalid');
  assert.equal(cssAnalysis('.a{color:bogus}').status,'partial');
});

test('외부 파일은 열지 않고 문법 오류와 보고서 한도에서 불완전한 규칙을 노출하지 않는다',()=>{
  const input='@import "file:///this-path-does-not-exist";.x{background:url("private.png")}';
  const r=cssAnalysis(input);
  assert.equal(r.status,'partial');
  assert.equal(r.rules[0].opaque,true);
  assert.ok(!JSON.stringify(r).includes('private.png'));
  assert.equal(cssAnalysis('! invalid!!!').status,'syntax');
  for(const css of ['가'.repeat(44000),'.x{color:red}'.repeat(1025),
    '.x{'+'color:red;'.repeat(4097)+'}','@media all{'.repeat(34)+'.x{}'+'}'.repeat(34)]) {
    const report=cssAnalysis(css);
    assert.equal(report.status,'limit');
    assert.equal(report.sourceSha256,digest(css));
    assert.ok(!report.rules);
  }
});
