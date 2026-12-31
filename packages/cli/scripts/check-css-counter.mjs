// 한 실행에 한 플랫폼만 지정한다. 별도 개발 서버와 가상 기기에서 시험한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {once} from 'node:events';
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {compile} from '../src/bundle.mjs';
import {devCompiler} from '../src/refresh.mjs';
import {digest} from '../src/graph-files.mjs';
import {mobileInput} from './record-host.mjs';
import {watchInterrupt} from './dev-interrupt.mjs';
import {observeUtilities} from './utilities/observe.mjs';
import {observeClip} from './clip/observe.mjs';
import {observeNested} from './nested/observe.mjs';
import {observeFrames} from './frames/observe.mjs';
import {observeForm} from './form/observe.mjs';
import {observeType} from './type/observe.mjs';
import {observeList} from './measured/observe.mjs';
import {observeLayout} from './grid/observe.mjs';
import {observeOrder,stale} from './async/observe.mjs';
import {projectInfo,simctl} from '../src/common.mjs';

const [dir,bundler,platform,id,socket,kind,generated]=process.argv.slice(2);
const grid=kind==='grid',measured=kind==='measured',type=kind==='type',frames=kind==='frames';
const flex=kind==='flex',cascade=kind==='cascade',layout=grid||flex||cascade;
const utilities=kind==='utilities',nested=kind==='nested',clip=kind==='clip';
const form=kind==='form';
const custom=form||nested||clip||frames||type||measured;
assert.ok(!kind||kind==='async'||layout||utilities||custom);
const order=kind==='async';
const framework=cascade?generated:undefined;
assert.ok(!framework||['vue','svelte'].includes(framework));
const entry=framework?'App.'+framework:'App.jsx';
assert.ok(dir&&['vite','rspack'].includes(bundler)&&['web','android','ios'].includes(platform));
const apple=platform==='ios',web=platform==='web';
const {PATH,USER,HOME,TMPDIR}=process.env;
const opts={env:{PATH,USER,HOME,TMPDIR},timeout:30000,stdio:'pipe',encoding:'utf8'};
if(apple) {
  assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
  assert.match(id,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
  assert.ok(!execFileSync('xcrun',[...simctl,'listapps',id],opts).includes('dev.spinon.preview.'));
} else if(!web) assert.match(id,/^emulator-\d+$/);
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const root=resolve(dir),project=join(root,'app');
mkdirSync(root,{mode:0o700});
const example=order||utilities?'./'+kind+'/':'../examples/'+(layout||custom?kind:'counter')+'/';
cpSync(new URL(example,import.meta.url),project,{recursive:true});
if(utilities){
  const source=readFileSync(generated,'utf8');
  assert.equal(digest(source),'c11cf6cff5c8e4b3053da8d328cda229884a6b59f9b4f3910d5b1a1f2023740b');
  const file=join(project,'App.css');
  writeFileSync(file,source+readFileSync(file,'utf8'));
}
const save=(name,value)=>writeFileSync(join(root,name+'.json'),JSON.stringify(value,null,2)+'\n');
if(framework)writeFileSync(join(project,'spinon.json'),JSON.stringify({schemaVersion:1,entry,framework,renderer:'document'}));
// 문서 앱의 기본 탭 보호도 실제 개발 서버가 제공하는 웹 번들에 포함된다.
const webButtonTaps=web?(projectInfo(project).webButtonTaps??'same-button'):undefined;
const bundle=framework?
  await (await import('../src/frameworks.mjs')).compileFramework(project,platform,'development',framework,bundler,webButtonTaps):
  await devCompiler(compile,project,platform,bundler,'document',webButtonTaps)();
const css=readFileSync(join(project,'App.css'),'utf8');
assert.equal(bundle.css,css);
assert.ok(bundle.shell.includes('<style>'+css+'</style>'));
const {modules,files}=bundle.report;
assert.equal(files.filter(f=>f.name.endsWith('.js')).length,1);
assert.equal(files[0].sha256,digest(bundle.code));
const flags=['--project',project,'--platform',platform,...(web?[]:['--device',id])];
const events=[],steps=[];
const child=spawn(process.execPath,[cli,'dev',...flags,'--bundler',bundler,'--json'],{stdio:['ignore','pipe','inherit']});
const done=once(child,'exit');
const {signal,finish}=watchInterrupt(web);
createInterface({input:child.stdout}).on('line',line=>{
  const data=JSON.parse(line).data;
  if(data) events.push(data);
});
async function until(label,fn,timeout=20000){
  const end=Date.now()+timeout;
  do {
    signal.throwIfAborted();
    const value=fn();
    if(value) return value;
    if(child.exitCode!==null) break;
    await sleep(180,undefined,{signal});
  }while(Date.now()<end);
  assert.fail(label+' '+events.slice(-8).map(e=>e.type).join(','));
}
const browser='css-counter-'+randomUUID();
const agent=(...args)=>execFileSync(process.env.AGENT_BROWSER_BIN||'agent-browser',['--session',browser,...args],opts);
let opened=false;
const failures=[];
try {
  const {app,session,url}=await until('시작',()=>events.find(e=>e.type==='ready'),1200000);
  const built=events.find(e=>e.type==='built');
  assert.equal(built.bundler,bundler);
  assert.equal(built.sha256,files[0].sha256);
  const host=web?null:mobileInput(platform,app,id,socket);
  const js=text=>JSON.parse(agent('eval',text));
  if(web) {
    opened=true;
    agent('open',url);
    // 열기 중 받은 신호는 다음 동기 브라우저 명령 전에 처리한다.
    await sleep(0,undefined,{signal});
    agent('set','viewport','360','640');
    assert.equal(js("document.querySelector('style').textContent"),css);
  }
  save('build',{platform,bundler,framework,modules,files,css:digest(css),entry:digest(readFileSync(join(project,entry))),
    ...(web&&{browser:js('navigator.userAgent')})});
  const selector=type||frames||nested||clip?'#app p,#app button':measured?'#app button,#app p':layout||utilities?'#app .page,#app .page *':'#app .card,#app .card *,#app .page *';
  const observe=()=>web?js("Array.from(document.querySelectorAll('"+selector+"'),el=>{const c=getComputedStyle(el);return {tag:el.localName,label:el.textContent,enabled:!el.disabled,frame:el.getBoundingClientRect().toJSON(),fontSize:c.fontSize,color:c.color,display:c.display,background:c.backgroundColor}})"):host.observe(clip?'영역 검사':nested?/^(교체 시작|문서 끝|처음|끝)$/:frames?/^(화면 검사|마지막 줄)$/:type?'글자 검사':measured?/^곡 \d+$/:cascade?'변수 검사':utilities?'스타일 검사':order?'순서 검사':grid?'격자 검사':flex?'배치 검사':'내 카운터');
  await until('문서',()=>{
    if(nested||clip)assert.ok(!events.some(e=>e.type.endsWith('-error')),events.map(e=>e.type).join(','));
    return events.some(e=>e.type==='document-frame');
  },60000);
  const inspect=()=>JSON.parse(execFileSync(process.execPath,[cli,'inspect','tree',...flags,'--session',session,'--json'])).data;
  let button;
  if(order||layout||utilities||custom){
    const capture=stage=>{
      const png=join(root,stage+'.png');
      if(web)agent('screenshot',png);
      else host.capture(png);
    };
    const changeStyle=()=>writeFileSync(join(project,'App.css'),grid?
      css.replace('flex; width: 320px','flex; width: 304px').replace('column-gap: 8px','column-gap: 12px'):
      flex?css.replace('flex; width: 320px','flex; width: 290px'):
      cascade?css.replace('var(--delta, 1rem)','var(--delta, 1.5rem)'):
      css.replace('padding: 20px','padding: 40px'));
    const run=form?observeForm:clip?observeClip:nested?observeNested:frames?observeFrames:type?observeType:measured?observeList:utilities?observeUtilities:layout?observeLayout:observeOrder;
    await run({session,events,kind,framework,web,host,agent,observe,inspect,until,save,capture,changeStyle,socket});
    if(order&&process.env.SPINON_ASYNC_MCP==='1'){
      const test=fileURLToPath(new URL('../test/mcp.test.mjs',import.meta.url));
      const output=execFileSync(process.execPath,['--test','--test-reporter=spec',
        '--test-name-pattern=실행 중인 문서 앱',test],{
        env:{...process.env,SPINON_DOCUMENT_PROJECT:project},encoding:'utf8',timeout:45000,
      });
      const result=output.split('\n').find(line=>line.endsWith('CLI MCP STALE ok'));
      assert.ok(result);
      save('mcp',result);
    }
  }else for(const [stage,count] of [['zero',0],['one',1],['two',2],['disabled',2]]) {
    if(button) {
      const {x,y,width,height}=button.frame;
      const point=[x+width/2,y+height/2].map(n=>String(Math.round(n)));
      if(web) {
        agent('mouse','move',...point);
        agent('mouse','down','left');
        agent('mouse','up','left');
      } else host.tap(...point);
    }
    await sleep(500,undefined,{signal});
    let rows,scene;
    try {
      await until(stage,()=>{
        rows=observe();
        scene=inspect();
        return rows.some(row=>row.label==='조회 실패')||
          (rows.some(row=>row.label==='횟수 '+count)&&scene&&
           scene.nodes.find(n=>n.tag==='button')?.disabled===(count===2)&&
           (!steps.length||stage==='disabled'||scene.revision>steps.at(-1).revision));
      });
    } finally {
      save(stage,{rows,scene:scene&&{...scene,id:undefined,session:undefined}});
      const png=join(root,stage+'.png');
      if(!signal.aborted){
        if(web) agent('screenshot',png);
        else host.capture(png);
      }
    }
    button=rows.find(x=>web?x.tag==='button':x.role?.endsWith('Button'));
    console.log(platform,stage,rows.map(r=>r.label).filter(Boolean).join('|'));
    assert.ok(rows.some(row=>row.label==='횟수 '+count));
    assert.equal(button.label,count===2?'완료':'추가');
    assert.equal(button.enabled,count!==2);
    assert.equal(scene.generation,1);
    const nodes=scene.nodes.filter(n=>n.tag!=='#text'&&n.tag!=='main');
    assert.deepEqual(nodes.map(n=>n.tag),['div','p','div','p','button']);
    const keys=nodes.map(n=>n.node);
    if(steps.length) assert.deepEqual(keys,steps[0].keys);
    steps.push({stage,revision:scene.revision,keys});
  }
  assert.ok(!events.some(e=>e.type.endsWith('-error')||e.type==='style-fallback'));
  assert.equal(events.filter(e=>e.type==='reloaded').length,order||layout?1:0);
} catch(error) {
  failures.push(error);
} finally {
  const stop=async()=>{
    if(child.exitCode===null&&child.signalCode===null) child.kill('SIGINT');
    const [code]=await done;
    assert.equal(code,0);
    if(order&&events.some(e=>e.type==='ready'))save('closed',stale(events.find(e=>e.type==='ready').session));
  };
  const close=()=>{if(opened)agent('close');};
  await finish(failures,[stop,close]);
}
