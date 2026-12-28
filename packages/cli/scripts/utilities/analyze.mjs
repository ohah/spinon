// 실제 삽입 바이트와 파싱한 규칙을 생성 원문에 대조한다. 네이티브 앱은 별도 실행기가 확인한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,readFileSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import postcss from 'postcss';
import {digest} from '../../src/graph-files.mjs';

const [path,generated,mode]=process.argv.slice(2);
assert.ok(path&&generated&&(!mode||mode==='--records-only'));
const root=resolve(path);
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const read=name=>readFileSync(new URL(name,import.meta.url),'utf8');
const source=readFileSync(generated,'utf8');
assert.equal(digest(source),'c11cf6cff5c8e4b3053da8d328cda229884a6b59f9b4f3910d5b1a1f2023740b');
const css=source+read('App.css');
const r=postcss.parse(css);
let baseline;
for(const bundler of ['vite','rspack'])for(const platform of ['web','android','ios']){
  const dir=join(root,bundler,platform);
  const project=join(dir,'app'),report=join(dir,'analysis.json');
  if(!mode){
    assert.equal(readFileSync(join(project,'App.css'),'utf8'),css);
    assert.equal(readFileSync(join(project,'App.jsx'),'utf8'),read('App.jsx'));
    const temp=mkdtempSync(join(tmpdir(),'spinon-css-analysis-'));
    try{
      const out=join(temp,'out');
      const response=JSON.parse(execFileSync(process.execPath,[cli,'analyze','--project',project,
        '--platform',platform,'--bundler',bundler,'--out',out,'--json'],{encoding:'utf8'}));
      const bytes=readFileSync(join(out,'analysis.json'));
      assert.deepEqual(response.data,JSON.parse(bytes));
      const {owner,offset,contentBytes}=response.data.embedded.files[0];
      assert.equal(owner,platform==='web'?'index.html':'shell.html');
      assert.deepEqual(readFileSync(join(out,owner)).subarray(offset,offset+contentBytes),Buffer.from(css));
      for(const file of response.data.files)assert.equal(file.sha256,digest(readFileSync(join(out,file.name))));
      writeFileSync(report,bytes,{flag:'wx'});
    }finally{rmSync(temp,{recursive:true,force:true});}
  }
  const data=JSON.parse(readFileSync(report));
  assert.equal(data.platform,platform);
  assert.equal(data.bundler,bundler);
  assert.equal(data.css.sourceSha256,digest(css));
  assert.equal(data.embedded.files[0].contentSha256,digest(css));
  assert.equal(data.css.status,'partial');
  baseline??=data.css;
  assert.deepEqual(data.css,baseline);
}

const {rules,declarations}=baseline;
const styles=rules.filter(d=>d.type==='style');
const atRules=rules.filter(d=>d.type!=='style'&&d.type!=='nested-declarations');
let grouped=0,regular=0,count=0;
const at={layer:['layer-block','layer-statement'],media:['media'],supports:['supports'],property:['property']};
const locate=(node,list)=>list.find(item=>item.line===node.source.start.line&&item.column===node.source.start.column);
r.walkAtRules(node=>{
  const row=locate(node,atRules);
  assert.ok(at[node.name].includes(row.type));
  if(row.type==='layer-block')assert.deepEqual(row.layer,[node.params]);
  if(row.type==='property'){
    assert.deepEqual([row.name,row.syntax.type,row.inherits,row.hasInitialValue],['--tw-font-weight','universal',false,false]);
    assert.deepEqual(node.nodes.map(d=>[d.prop,d.value]),[['syntax','"*"'],['inherits','false']]);
  }
  grouped++;
});
function compare(d,entry){
  const prefix=entry.prefixes?'-'+entry.prefixes.join('-')+'-':'';
  assert.equal(prefix+entry.property,d.prop);
  assert.equal(entry.important,!!d.important);
  // 이 고정 출력에는 주석·문자열 안의 var가 없다. 일반 파싱에는 이 식을 사용하지 않는다.
  const names=[...d.value.matchAll(/var\((--[\w-]+)/g)].map(m=>m[1]);
  assert.deepEqual((entry.references||[]).map(v=>v.name),names);
  count++;
}
r.walkRules(node=>{
  const row=locate(node,styles);
  const expected=node.nodes.filter(d=>d.type==='decl');
  assert.equal(row.declarations.length,expected.length);
  assert.equal(row.parent,locate(node.parent,rules)?.id??null);
  expected.forEach((d,i)=>compare(d,row.declarations[i]));
  regular++;
});
r.walkDecls(d=>{
  if(d.parent.type==='atrule'&&d.parent.name==='supports'){
    const group=locate(d.parent,atRules);
    const row=rules.find(item=>item.type==='nested-declarations'&&item.parent===group.id);
    compare(d,row.declarations[0]);
  }
});
assert.deepEqual([regular,grouped,count],[56,12,121]);
assert.deepEqual([styles.length,atRules.length,declarations],[regular,grouped,count]);
const utilities=styles.filter(row=>row.line>=170&&row.line<=201);
assert.deepEqual(utilities.map(row=>row.selectors[0][0].name),[
  'flex','items-center','gap-2','rounded-md','bg-brand-600',
  'p-4','font-semibold','text-white','hover:bg-brand-700','sm:p-6',
]);
for(const [i,item] of utilities.entries()){
  let group=rules[item.parent];
  if(i>=8){
    const condition=group.query.mediaQueries[0].condition.value;
    assert.equal(condition.name,i===8?'hover':'width');
    group=rules[group.parent];
  }
  assert.deepEqual(group.layer,['utilities']);
}
assert.equal(utilities[0].declarations[0].display.inside,'flex');
assert.equal(utilities[1].declarations[0].alignment.value,'center');
console.log(JSON.stringify({styles:regular,groups:grouped,declarations:count,utilities:utilities.length}));
