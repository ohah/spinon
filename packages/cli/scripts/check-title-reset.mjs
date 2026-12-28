import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { mobile } from './record-host.mjs';

const [dir, out, id, socket] = process.argv.slice(2);
const {PATH,HOME,USER,TMPDIR,IDB,SPINON_SIM_DEVICE_SET}=process.env;
assert.ok(dir && out && id && socket && SPINON_SIM_DEVICE_SET);
const pkg=JSON.parse(readFileSync(join(dir,'preview.json')));
const app=mobile('ios',dir,pkg,id,socket);
const expected=[['유효','화면 제목'],['미지정'],['중복'],['공백'],['복구','다음 제목']];
mkdirSync(out,{mode:0o700});
try {
  app.start();
  for (const [stage,label] of expected) {
    let items;
    for (let i=0;i<15;i++){
      await sleep(350);
      const raw=JSON.parse(execFileSync(IDB||'idb',['--companion',socket,'ui','describe-all'],
        {env:{PATH,HOME,USER,TMPDIR},timeout:20000,encoding:'utf8',stdio:'pipe'}));
      if (raw.some(r=>r.role==='AXApplication' && r.AXLabel==='스피논') &&
          raw.some(r=>r.role==='AXStaticText' && r.AXLabel===stage)) {
        items=raw.map(({role,AXLabel:label,frame,enabled})=>({role,label,frame,enabled}));
        break;
      }
    }
    assert.ok(items,stage);
    writeFileSync(join(out,stage+'.json'),JSON.stringify(items,null,2)+'\n');
    app.capture(join(out,stage+'.png'));
    const names=items.filter(r=>r.role==='AXHeading').map(r=>r.label);
    assert.deepEqual(names,label?[label]:[]);
    console.log(stage,names.length);
    if (stage==='복구') break;
    const button=items.find(r=>r.role==='AXButton' && r.label==='다음' && r.enabled);
    const {x,y,width,height}=button.frame;
    app.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
  }
} finally {app.close();}
