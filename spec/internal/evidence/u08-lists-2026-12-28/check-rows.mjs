import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFileSync,writeFileSync,mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { mobile } from '../../../../packages/cli/scripts/record-host.mjs';

const [dir,out,id,socket] = process.argv.slice(2);
const json = name=>JSON.parse(readFileSync(join(dir,name)));
const {platform,mode,renderer,bundler} = json('report.json');
assert.equal(mode,'production');
assert.equal(renderer,'document');
const host = mobile(platform,dir,json('preview.json'),id,socket);
const ios = platform==='ios';
function point(frame,fraction) {
  const x = Math.round(frame.x+frame.width/2);
  const y = Math.round(frame.y+frame.height*fraction);
  const {PATH,HOME,USER,TMPDIR,IDB} = process.env;
  return JSON.parse(execFileSync(IDB,['--companion',socket,'ui','describe-point',String(x),String(y),'--nested'],
    {env:{PATH,HOME,USER,TMPDIR},timeout:10000}));
}
const steps = [
  ['순서 바꾸기',['가람','나래']],['모두 지우기',['나래','가람']],['복원',[]],['순서 바꾸기',['가람','나래']],
];
mkdirSync(out,{mode:0o700});
try {
  const device = host.start();
  for (const [i,[label,names]] of steps.entries()) {
    let tree;
    for (let n=0;n<8;n++) {
      await sleep(380);
      tree = host.observe();
      if (tree.some(item=>item.label===label)) break;
    }
    const buttons = tree.filter(n=>n.role===(ios?'AXButton':'android.widget.Button'));
    assert.equal(buttons.length,1);
    assert.equal(buttons[0].label,label);
    assert.ok(buttons[0].enabled);
    const lists = tree.filter(n=>ios ? n.roleDescription==='list' : n.role==='android.widget.ListView');
    assert.equal(lists.length,Number(names.length>0));
    assert.ok(!tree.some(n=>n.label==='화면 밖'));
    const points = ios && lists.length ? [point(lists[0].frame,0.25),point(lists[0].frame,0.75)] : [];
    const rows = ios ? points.map(n=>({label:n.AXLabel,role:n.role,frame:n.frame})) :
      tree.filter(n=>n.label==='가람'||n.label==='나래');
    writeFileSync(join(out,i+'.json'),JSON.stringify({platform,bundler,device,tree,points},null,2)+'\n');
    host.capture(join(out,i+'.png'));
    assert.deepEqual(rows.map(n=>n.label),names);
    assert.ok(rows.every(n=>n.role===(ios?'AXStaticText':'android.widget.TextView')));
    if (rows.length) assert.ok(rows[0].frame.y+rows[0].frame.height<=rows[1].frame.y);
    console.log(platform,i,label,names);
    const {x,y,width,height} = buttons[0].frame;
    if (i+1<steps.length) host.tap(String(Math.round(x+width/2)),String(Math.round(y+height/2)));
  }
} finally {
  host.close();
}
