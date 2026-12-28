// 별도 Simulator에 설치한 현재 앱의 제목과 버튼을 확인하고 나서만 입력한다.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { mobile } from './record-host.mjs';

const [dir, out, id, socket, mode='history'] = process.argv.slice(2);
const load = file=>readFileSync(join(dir,file));
const pkg = JSON.parse(load('preview.json'));
const {platform,renderer,mode:build,bundler,files} = JSON.parse(load('report.json'));
assert.equal(platform,'ios');
assert.equal(renderer,'document');
assert.equal(build,'production');
assert.ok(['history','before','unmarked','disabled','duplicate','scroll','titles'].includes(mode));
const app = mobile(platform,dir,pkg,id,socket);
const {PATH,HOME,USER,TMPDIR,IDB} = process.env;
const ui = (...args)=>execFileSync(IDB||'idb',['--companion',socket,'ui',...args],
  {env:{PATH,HOME,USER,TMPDIR},timeout:20000,encoding:'utf8',stdio:['ignore','pipe','pipe']});
const steps = [];
const save = (name,data)=>writeFileSync(join(out,name+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
mkdirSync(out,{mode:0o700});
const long = [2,466,282,466];
async function frame(stage,heading,action) {
  await sleep(620);
  let nodes;
  for (let i=0;i<8;i++) {
    nodes=JSON.parse(ui('describe-all')).map(({role,AXLabel:label,frame,enabled})=>({role,label,frame,enabled}));
    if (nodes.some(n=>n.label===heading && ['AXStaticText','AXHeading'].includes(n.role))) break;
    await sleep(300);
  }
  assert.ok(nodes.some(n=>n.role==='AXApplication' && n.label==='스피논'));
  save(stage,nodes);
  app.capture(join(out,stage+'.png'));
  assert.equal(nodes.filter(n=>n.label===heading && ['AXStaticText','AXHeading'].includes(n.role)).length,1,stage+' '+heading);
  if (mode==='titles') assert.deepEqual(nodes.filter(n=>n.role==='AXHeading').map(n=>n.label),[heading]);
  steps.push([stage,heading,action||null]);
  if (Array.isArray(action)) ui('swipe',...action.map(String),'--duration','0.34','--delta','12');
  else if (action) {
    const buttons=nodes.filter(n=>n.label===action && n.role==='AXButton' && n.enabled);
    assert.equal(buttons.length,1);
    const {x,y,width,height}=buttons[0].frame;
    app.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
  }
}
try {
  const device=app.start();
  assert.deepEqual(device.viewport,[402,874]);
  await frame('root','처음 목록',long);
  await frame('initial','처음 목록','상세 열기');
  await frame('pushed','상세 42','상세 교체');
  await frame('replaced','상세 43',[130,466,370,466]);
  await frame('center','상세 43',[18,466,282,466]);
  await frame('outside','상세 43',[2,466,68,466]);
  if (mode==='scroll') {
    await frame('short','상세 43',[2,726,2,162]);
    await frame('scrolled','상세 끝',[2,162,2,726]);
    await frame('top','상세 43',long);
  } else await frame('short','상세 43',long);
  if (mode==='history' || mode==='scroll' || mode==='titles') {
    await frame('returned','처음 목록','상세 열기');
    await frame('again','상세 42','목록으로');
    await frame('button','처음 목록');
  } else await frame('ignored','상세 43');
  save('result',{mode,bundler,device,steps,native:createHash('sha256').update(load('Spinon.app/Spinon')).digest('hex'),files});
  console.log(mode,bundler,steps.map(s=>s[1]).join(' → '));
} finally {
  app.close();
}
