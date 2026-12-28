import assert from 'node:assert/strict';
import {cpSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {summarize} from './summarize.mjs';

const source=process.argv[2];
const summary=summarize(source);
assert.deepEqual(summary,JSON.parse(readFileSync(join(source,'summary.json'),'utf8')));
const root=mkdtempSync(join(tmpdir(),'e08-check-'));
const dir=join(root,'copy');
try {
  cpSync(source,dir,{recursive:true});
  const file=join(dir,'ios-vite-1.jsonl');
  const text=readFileSync(file,'utf8');
  const cases=[
    rows=>{rows[0].tag++;},
    rows=>{rows[1].prepareNs=0;},
    rows=>{rows[2].changedCache=0;},
    rows=>{rows[3].mode='cache';},
    rows=>{rows[19].cache='accepted';},
    rows=>{rows[20].round=0;},
    rows=>{rows[28].ns[5]++;},
    rows=>{rows[29].value=rows[28].value;},
    rows=>{rows[30].cache='rejected';},
    rows=>{rows[31].ns[2]=0;},
    rows=>{rows.splice(34,1);},
    rows=>{rows.reverse();},
  ];
  for(const change of cases){
    const rows=text.trim().split('\n').map(v=>JSON.parse(v));
    change(rows);
    writeFileSync(file,rows.map(row=>JSON.stringify(row)).join('\n')+'\n');
    assert.throws(()=>summarize(dir),assert.AssertionError);
  }
  cpSync(join(dir,'ios-vite-2.jsonl'),file);
  assert.throws(()=>summarize(dir),/중복 프로세스/);
  console.log('측정',summary.measured,'실패 경로',cases.length+1);
} finally {
  rmSync(root,{recursive:true,force:true});
}
