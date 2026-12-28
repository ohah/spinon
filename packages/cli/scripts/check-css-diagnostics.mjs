import assert from 'node:assert/strict';
import {randomUUID} from 'node:crypto';
import {execFileSync,spawnSync} from 'node:child_process';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {digest} from '../src/graph-files.mjs';

const [dir,mode]=process.argv.slice(2);
const verify=mode==='--verify';
assert.ok(dir&&(!mode||verify));
const output=resolve(dir);
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const fixtures=fileURLToPath(new URL('./css-diagnostics/',import.meta.url));
const hashList=readFileSync(join(fixtures,'fixtures.sha256'),'utf8');
const files=Object.fromEntries(hashList.trim().split('\n').map(line=>{
  const [hash,name]=line.split('  ');
  assert.match(name,/^[a-z-]+\.css$/);
  assert.equal(digest(readFileSync(join(fixtures,name))),hash);
  return [name,hash];
}));
assert.equal(Object.keys(files).length,6);
assert.equal(files['unsupported-sticky.css'],'f8e24ae695c0452ccf243f66deb8fd7d56df4d6fc75969b15664a3aecf8fd545');
const block='RuntimeBlockPositioningV1',root='RuntimeRootHtmlTextPaintV1';
const targets=[['web','browser'],['android',block],['ios',block],['android',root],['ios',root]];
const sticky='CSS_POSITION_UNSUPPORTED';
function expected(name,profile){
  const matches=profile===block;
  switch(name){
    case 'unsupported-sticky.css':return matches?[[sticky,1,1]]:[];
    case 'supported.css':return [];
    case 'reordered.css':return matches?[[sticky,2,3]]:[];
    case 'repeated.css':return matches?[[sticky,1,9],[sticky,2,9]]:[];
    case 'selector.css':return [['CSS_SELECTOR',1,1],...matches?[[sticky,1,25]]:[]];
    case 'syntax.css':return [['CSS_SYNTAX',1,1]];
    default:throw Error(name);
  }
}
function browser(){
  const {PATH,HOME,USER,TMPDIR}=process.env;
  const name='sc-diag-'+randomUUID();
  const run=(...args)=>execFileSync(process.env.AGENT_BROWSER_BIN||'agent-browser',['--session',name,...args],
    {env:{PATH,HOME,USER,TMPDIR},timeout:30000,encoding:'utf8'});
  try {
    run('open','about:blank');
    const values=['unsupported-sticky.css','supported.css'].map(file=>readFileSync(join(fixtures,file),'utf8'));
    return JSON.parse(run('eval','({version:navigator.userAgent,styles:'+JSON.stringify(values)+
      '.map(css=>{const el=document.body.appendChild(document.createElement("div"));'+
      'el.style.cssText=css;const s=getComputedStyle(el);return [s.position,s.top,s.display];})})'));
  } finally {run('close');}
}
function collect(){
  const rows=[];
  for(const [platform,profile] of targets)for(const file of Object.keys(files)){
    const result=spawnSync(process.execPath,[cli,'check-css','--file',join(fixtures,file),
      '--platform',platform,'--profile',profile,'--json'],{encoding:'utf8',timeout:20000});
    assert.ifError(result.error);
    assert.equal(result.stderr,'');
    assert.ok(!result.stdout.includes(fixtures));
    rows.push({exit:result.status,response:JSON.parse(result.stdout)});
  }
  return {scenario:'SC-DIAG-001',version:'0.1.0-draft',node:process.versions.node,
    fixtures:digest(hashList),browser:browser(),rows};
}
if(!verify)mkdirSync(output,{mode:0o700});
let previous;
for(const name of ['first','second']){
  const path=join(output,name+'.json');
  if(!verify)writeFileSync(path,JSON.stringify(collect(),null,2)+'\n',{flag:'wx'});
  const input=JSON.parse(readFileSync(path,'utf8'));
  assert.equal(input.fixtures,digest(hashList));
  assert.equal(input.scenario,'SC-DIAG-001');
  assert.equal(input.version,'0.1.0-draft');
  assert.match(input.browser.version,/HeadlessChrome\/159\./);
  assert.deepEqual(input.browser.styles,[['sticky','0px','block'],['relative','0px','block']]);
  let i=0;
  for(const [platform,profile] of targets)for(const file of Object.keys(files)){
    const {exit,response:r}=input.rows[i++];
    const entries=expected(file,profile);
    assert.equal(exit,entries.length?6:0);
    assert.equal(r.ok,!entries.length);
    assert.equal(r.command,'check-css');
    assert.equal(r.schemaVersion,1);
    if(entries.length)assert.equal(r.error.code,'BUILD');
    const details=r.ok?r.data:r.error.details;
    assert.deepEqual([details.platform,details.profile,details.file,details.sourceSha256],[platform,profile,file,files[file]]);
    assert.deepEqual(details.diagnostics.map(d=>[d.id,d.line,d.column]),entries);
    if(file==='unsupported-sticky.css'||file==='supported.css')
      assert.deepEqual([details.declarations,details.positions],[3,1]);
    for(const d of details.diagnostics){
      assert.equal(d.file,file);
      assert.equal(d.severity,'error');
      assert.ok(d.message.length);
      if(d.id===sticky)assert.deepEqual([d.property,d.value],['position','sticky']);
    }
  }
  assert.equal(i,input.rows.length);
  if(previous)assert.deepEqual(input,previous);
  previous=input;
}
console.log('SC-DIAG-001 CLI 60회와 Chrome 2회 확인');
