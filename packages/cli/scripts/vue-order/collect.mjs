// 두 설치 위치의 비교 빌드와 별도로 CLI가 만든 앱을 기기에서 실행한다.
import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {root} from '../../src/common.mjs';
import {digest} from '../../src/graph-files.mjs';
import {browser,mobile} from '../record-host.mjs';
import {setup} from './layout.mjs';

const [original,builds,scratch,output,android,ios,socket]=process.argv.slice(2);
assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
mkdirSync(output);
const save=(name,data)=>writeFileSync(join(output,name+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const platforms=['web','android','ios'];
const rows=[];
for(const [revision,repo] of [['before',resolve(original)],['after',root]]){
  const base=join(scratch,revision);
  mkdirSync(base);
  const {build}=await setup(base,repo);
  for(const platform of platforms)for(const mode of ['development','production']){
    for(const order of ['a','z']){
      const {report}=await build(order,platform,mode);
      const {files,modules,diagnostics}=report;
      rows.push({revision,platform,mode,order,files,modules,diagnostics});
    }
  }
}
save('builds',rows);
for(const platform of platforms){
  const dir=join(builds,platform);
  const load=file=>readFileSync(join(dir,file));
  const report=JSON.parse(load('report.json'));
  assert.equal(report.platform,platform);
  assert.equal(report.mode,'production');
  assert.equal(report.bundler,'rspack');
  assert.equal(report.framework,'vue');
  for(const f of report.files){
    const bytes=load(f.name);
    assert.equal(bytes.length,f.bytes);
    assert.equal(digest(bytes),f.sha256);
  }
  for(const row of rows.filter(r=>r.revision==='after'&&r.platform===platform&&r.mode==='production')){
    assert.deepEqual(report.files,row.files);
    assert.deepEqual(report.modules,row.modules);
  }
  const web=platform==='web';
  const host=web?await browser(load):mobile(platform,dir,JSON.parse(load('preview.json')),platform==='android'?android:ios,socket);
  try{
    const device=await host.start();
    save(platform+'-build',{device,report});
    for(let count=0;count<=2;count++){
      const label='선택 원본 '+count;
      let tree;
      for(let i=0;i<24;i++){
        await sleep(i?250:550);
        tree=host.observe('수량 선택');
        if(tree.some(row=>row.label===label))break;
      }
      const name=platform+'-'+count;
      save(name,tree);
      host.capture(join(output,name+'.png'));
      const buttons=tree.filter(row=>row.tag==='button'||row.role?.endsWith('Button'));
      assert.equal(buttons.length,1);
      const [button]=buttons;
      assert.ok(button.enabled);
      assert.equal(button.label,label);
      console.log(platform,label);
      if(count===2)break;
      const {x,y,width,height}=button.frame;
      host.tap(...[x+width/2,y+height/2].map(v=>String(Math.round(v))));
    }
  }finally{await host.close();}
}
