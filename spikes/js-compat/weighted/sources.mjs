import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {check} from './check.mjs';

const names=['script','modules','external','presented','button','text','viewport','style','snapshot'];
const counts=(accepted=0,full=0,removed=0)=>({accepted,full,removed,failed:0});

function expected(phase,depth){
  const start=phase==='start', after=phase==='after';
  const commands=Object.fromEntries(names.map(name=>[name,counts()]));
  if(!start)commands.script=after?counts(66,1,66):counts(65,1,1);
  return {version:'0.1.0-draft',capacity:64,peak:start?0:64,
    depth:phase==='full'?depth:[0,0,0],stopped:false,commands,
    selected:{timer:0,frame:0,network:0,settings:0}};
}

export function verify(raw,policy){
  assert.ok(['strict','weighted'].includes(policy));
  const lines=raw.trim().split(/\r?\n/);
  assert.equal(lines.length,71);
  const phases=[[1,'start'],[2,'full'],[70,'after']];
  const first=check(lines.filter(line=>!line.startsWith('stats ')).join('\n'),policy);
  const failed=lines.filter(row=>row.startsWith('request ')&&row.includes(' result=-5 '));
  assert.equal(failed.length,1);
  const rejected=Number(failed[0].match(/^request id=(\d+) /)[1]);
  const depth=[42,16,7];
  depth[rejected<42?0:rejected<58?1:2]--;
  for(const [index,phase] of phases){
    const prefix='stats '+phase+' ';
    assert.ok(lines[index].startsWith(prefix),phase);
    const actual=JSON.parse(lines[index].slice(prefix.length));
    assert.deepEqual(actual,expected(phase,depth));
  }
  return {first,rejected,depth};
}

if(import.meta.main){
  const root=process.argv[2];
  const results=[];
  for(const platform of ['ios','android'])for(const policy of ['strict','weighted']){
    for(let i=1;i<=5;i++){
      const file=platform+'-'+policy+'-'+i+'.txt';
      results.push({file,...verify(readFileSync(join(root,file),'utf8'),policy)});
    }
  }
  console.log(JSON.stringify(results,null,2));
}
