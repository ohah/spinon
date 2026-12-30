import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {buildGraph} from '../src/graph.mjs';
import {digest} from '../src/graph-files.mjs';
import {mobile} from './record-host.mjs';

const [dir,platform,bundler,id,socket]=process.argv.slice(2);
assert.ok(dir && ['vite','rspack'].includes(bundler));
assert.ok(platform==='android'?/^emulator-\d+$/.test(id):
  platform==='ios' && /^[a-f0-9-]{36}$/i.test(id) && socket && process.env.SPINON_SIM_DEVICE_SET);
const root=resolve(dir),project=join(root,'project'),out=join(root,'build');
mkdirSync(root);
mkdirSync(project);
const files={
  'App.jsx':`import './base.css'
import {useState} from 'react'
export default function App(){
  const [result,set]=useState('Start')
  async function open(){
    try {
      const [a,b]=await Promise.all([import('./panel.js'),import('./panel.js')])
      set(old=>a===b?'Ready '+a.seen+' '+a.count+(old.startsWith('Ready')?' again':''):'Duplicate')
    } catch(e){set('Failed '+String(e))}
  }
  return <div><p>{result}</p><button id="go" onClick={open}>Open</button></div>
}`,
  'base.css':'body{margin:0}#app{padding:32px}p{height:52px;font-size:16px}#go{box-sizing:border-box;width:116px;height:40px;color:red}',
  'panel.js':"import {seen} from './first.js';import './panel.css';export {seen};export const count=globalThis.visits=(globalThis.visits||0)+1;",
  'first.js':"import './first.css';export const seen=getComputedStyle(document.querySelector('#go')).color;",
  'first.css':'#go{height:48px;color:blue}',
  'panel.css':'@import url(child.css);#go{color:green}',
  'child.css':'#go{width:84px}',
};
for (const [name,text] of Object.entries(files)) writeFileSync(join(project,name),text);
const runtimeId='runtime:0.1.0:chunk-styles';
const result=await buildGraph(project,out,platform,bundler,'dev.spinon.styles',runtimeId,{});
const read=name=>JSON.parse(readFileSync(join(out,name)));
const manifest=read('manifest.json');
const [{chunkId,imports}]=result.deferredStyles;
assert.deepEqual(imports.map(s=>s.resourceId),['first.css','panel.css']);
assert.deepEqual(manifest.chunks.find(c=>c.id===chunkId).resourceIds,['first.css','panel.css']);
assert.deepEqual(manifest.chunks.find(c=>c.id==='app.js').resourceIds,['app.css']);
assert.equal(manifest.runtimeId,runtimeId);
const host=mobile(platform,out,read('preview.json'),id,socket);
const frames=[];
try {
  const device=await host.start();
  const scale=platform==='android'?device.scale:1;
  for (const [stage,label,width,height] of [
    ['initial','Start',116,40],['tap','Ready rgb(0, 128, 0) 1',84,48],['repeat','Ready rgb(0, 128, 0) 1 again',84,48],
  ]) {
    let button,rows;
    for (let i=0;i<12;i++) {
      await sleep(250);
      rows=host.observe('Open');
      button=rows.find(r=>r.label==='Open' && r.role?.endsWith('Button'));
      if (button && rows.some(r=>r.label===label || r.label?.startsWith('Failed'))) break;
    }
    const png=join(root,stage+'.png');
    host.capture(png);
    frames.push({stage,rows,sha256:digest(readFileSync(png))});
    writeFileSync(join(root,'observed.json'),JSON.stringify({device,platform,bundler,runtimeId,chunkId,imports,frames},null,2)+'\n');
    console.log(stage,JSON.stringify(rows.map(row=>[row.label,row.frame])));
    assert.ok(button?.enabled && rows.some(r=>r.label===label));
    const box=button.frame;
    assert.ok(Math.abs(box.width/scale-width)<=1 && Math.abs(box.height/scale-height)<=1);
    if (stage!=='repeat') host.tap(String(Math.round(box.x+box.width/2)),String(Math.round(box.y+box.height/2)));
  }
} finally {
  host.close();
}
