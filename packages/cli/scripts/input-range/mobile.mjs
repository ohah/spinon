// 전용 에뮬레이터와 시뮬레이터에 설치한 일반 앱을 OS 입력으로 확인한다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {digest} from '../../src/graph-files.mjs';
import {mobile} from '../record-host.mjs';

const [phase,platform,path,record,id,socket]=process.argv.slice(2);
assert.ok(['before','after','focused'].includes(phase));
assert.ok(['android','ios'].includes(platform));
const android=platform==='android';
if(android)assert.match(id,/^emulator-\d+$/);
else assert.ok(process.env.SPINON_SIM_DEVICE_SET&&socket);
const dir=resolve(path);
const bytes=f=>readFileSync(join(dir,f));
const pkg=JSON.parse(bytes('preview.json'));
const report=JSON.parse(bytes('report.json'));
assert.equal(report.platform,platform);
for(const f of report.files){
  assert.equal(digest(bytes(f.name)),f.sha256);
  assert.equal(bytes(f.name).length,f.bytes);
}
mkdirSync(record);
const save=(file,data)=>writeFileSync(join(record,file+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
const host=mobile(platform,dir,pkg,id,socket);
const point=({x,y,width,height})=>[x+width/2,y+height/2].map(n=>String(Math.round(n)));
let rows;
const observe=async step=>{
  for(let i=0;i<12;i++){
    await sleep(i?250:600);
    rows=host.observe('Selection',{focus:true});
    if(rows.some(r=>r.label==='Code'))break;
  }
  const screen=join(record,step+'.png');
  host.capture(screen);
  save(step,{rows,png:digest(readFileSync(screen))});
  console.log(step,rows.filter(r=>r.label==='Code'||/^(Ready|State |Missing|Requested )/.test(r.label)).map(r=>[r.label,r.value]));
  assert.ok(rows.some(r=>r.label==='Code'));
};
const tap=label=>host.tap(...point(rows.find(r=>r.label===label).frame));
try{
  const device=host.start();
  save('build',{phase,platform,device,report,binary:digest(bytes(android?'Spinon.apk':'Spinon.app/Spinon'))});
  await observe('ready');
  if(phase==='before'){
    tap('Middle');
    await observe('missing');
    assert.ok(rows.some(r=>r.label==='Missing'));
  }else{
    const type=text=>{
      if(android)host.android('input','text',text);
      else execFileSync(process.env.IDB||'idb',['--companion',socket,'ui','text',text],{timeout:30000});
    };
    const check=(value,count,tick)=>{
      assert.equal(rows.find(r=>r.label==='Code').value,value);
      assert.ok(rows.some(r=>r.label==='State '+count+' '+value+' '+tick));
    };
    if(phase==='focused'){
      tap('Code');
      await sleep(890);
      const expected=['a💙bc','a7bc','a27bc','a29'];
      for(const [index,text] of ['0','7','2','9'].entries()){
        type(text);
        await sleep(540);
        await observe('edit'+index);
        check(expected[index],index+1,1);
      }
    }else{
      for(const [label,request] of [['Middle','1 3'],['Tick','1 3'],['Reverse','3 1'],['Tail','2 99']]){
        tap(label);
        await observe(label.toLowerCase());
        check('a💙bc',0,label==='Middle'?0:1);
        assert.ok(rows.some(r=>r.label==='Requested '+request));
      }
    }
  }
}finally{await host.close();}
