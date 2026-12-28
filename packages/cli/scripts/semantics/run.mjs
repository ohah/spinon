// 다른 앱이 없는 전용 기기와 합성 문자열만 있는 시험 프로젝트를 사용한다.
import assert from 'node:assert/strict';
import {execFileSync,spawn} from 'node:child_process';
import {once} from 'node:events';
import {copyFileSync,cpSync,mkdirSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {mobileInput} from '../record-host.mjs';
import {simctl} from '../../src/common.mjs';

const [dir,bundler,platform,id,socket]=process.argv.slice(2);
const ios=platform==='ios';
assert.ok(dir&&['vite','rspack'].includes(bundler)&&(ios||platform==='android'));
assert.match(id,ios?/^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i:/^emulator-\d+$/);
if(ios){
  assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
  const apps=execFileSync('xcrun',[...simctl,'listapps',id],{encoding:'utf8'});
  assert.ok(!apps.includes('dev.spinon.preview.'));
}
const root=resolve(dir),project=join(root,'app');
mkdirSync(root,{mode:0o700});
cpSync(new URL('./app/',import.meta.url),project,{recursive:true});
copyFileSync(new URL('../../../../assets/spinon-icon-192.png',import.meta.url),join(project,'icon.png'));
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const test=fileURLToPath(new URL('../../test/mcp.test.mjs',import.meta.url));
const flags=['--project',project,'--platform',platform,'--device',id,'--json'];
const events=[];
const child=spawn(process.execPath,[cli,'dev',...flags,'--bundler',bundler],{stdio:['ignore','pipe','inherit']});
const done=once(child,'exit');
createInterface({input:child.stdout}).on('line',line=>{
  const {data,error}=JSON.parse(line);
  if(data)events.push(data);
  if(error)console.error(error.code,error.details?.reason);
});
async function until(label,fn,limit=40000){
  const end=performance.now()+limit;
  do {
    const value=fn();
    if(value)return value;
    if(child.exitCode!==null||events.some(e=>e.type.endsWith('-error')))break;
    await sleep(250);
  }while(performance.now()<end);
  assert.fail(label+' '+events.slice(-5).map(e=>e.type).join(','));
}

// iOS 공통 예제 수집기는 제목을 제외하고 목록 가운데 한 지점만 읽는다.
// 이 입력은 두 행이 같은 높이이므로 행마다 가운데를 따로 관찰한다.
function iosControls(){
  const {PATH,HOME,USER,TMPDIR}=process.env;
  const read=(...args)=>JSON.parse(execFileSync(process.env.IDB||'idb',
    ['--companion',socket,'ui',...args],{env:{PATH,HOME,USER,TMPDIR},encoding:'utf8',timeout:20000}));
  const all=read('describe-all');
  if(!all.some(n=>n.role==='AXApplication'&&n.AXLabel==='스피논')||
     !all.some(n=>n.AXLabel==='조사 시험'))return [];
  const row=({role,AXLabel:label,AXValue:value,enabled,frame})=>({role,label,value,enabled,frame});
  const out=[];
  for(const item of all){
    if(!['AXHeading','AXStaticText','AXImage','AXButton','AXLink','AXTextField','AXGroup'].includes(item.role))continue;
    out.push(row(item));
    if(item.role==='AXGroup'&&item.role_description==='list'){
      const {x,y,width,height}=item.frame;
      for(const fraction of [.25,.75]){
        const pos=[x+width/2,y+height*fraction].map(n=>String(Math.round(n)));
        out.push(row(read('describe-point',...pos,'--nested')));
      }
    }
  }
  return out;
}

try {
  const {app,session}=await until('기동',()=>events.find(e=>e.type==='ready'),1200000);
  assert.equal(events.find(e=>e.type==='built').bundler,bundler);
  const host=mobileInput(platform,app,id,socket);
  const query=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,...flags,'--session',session],
    {encoding:'utf8',timeout:20000})).data;
  await until('문서',()=>events.some(e=>e.type==='document-frame'));
  let previous=0;
  for(const [step,button] of ['변경하기','원래대로','변경하기'].entries()){
    let rows,scene;
    try {
      await until(button,()=>{
        rows=ios?iosControls():host.observe('조사 시험');
        scene=query('inspect','tree');
        return rows.some(r=>r.label===button)&&scene.revision>previous;
      });
      const args=['--revision',String(scene.revision)];
      const controls=scene.nodes.filter(n=>n.accessibility);
      assert.equal(controls.length,9);
      const other=controls.filter(n=>n.tag==='button')[1];
      assert.equal(other.accessibility.enabled,step===1);
      assert.equal(other.accessibility.hasName,step===1);
      const one=query('inspect','node',String(other.node),...args);
      assert.deepEqual(one.nodes,[other]);
      const logs=query('logs','--limit','100');
      assert.doesNotMatch(JSON.stringify([scene,one,logs]),/private-(value|destination)|확인 그림|입력 이름|조사 시험|마지막 행|제출하기|숨은 본문|변경하기|복귀 링크/);
      const output=execFileSync(process.execPath,['--test','--test-reporter=spec',
        '--test-name-pattern=실행 중인 문서 앱',test],{
          env:{...process.env,SPINON_DOCUMENT_PROJECT:project},encoding:'utf8',timeout:45000});
      assert.ok(output.split('\n').some(s=>s.endsWith('CLI MCP STALE ok')));
      previous=scene.revision;
      console.log(platform,bundler,step,scene.frame,'CLI MCP STALE ok');
    } finally {
      const saved=scene&&{...scene,id:undefined,session:undefined};
      writeFileSync(join(root,step+'.json'),JSON.stringify({
        platform,bundler,step,rows,scene:saved,checked:scene?.revision===previous,
      },null,2)+'\n');
      host.capture(join(root,step+'.png'));
    }
    if(step<2){
      const {x,y,width,height}=rows.find(r=>r.label===button).frame;
      host.tap(...[x+width/2,y+height/2].map(v=>String(Math.round(v))));
    }
  }
  assert.ok(!events.some(e=>e.type.endsWith('-error')));
} finally {
  if(child.exitCode===null&&!child.signalCode)child.kill('SIGINT');
  const [status]=await done;
  assert.equal(status,0);
}
