import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {findChromiumExecutable,runChromiumPage,sha256File} from '../chromium-session.mjs';
import {prepare,observe} from './block-page.mjs';

const read=url=>JSON.parse(readFileSync(url,'utf8'));
const root=new URL('../../../',import.meta.url);
const historical=new URL('spec/internal/evidence/s08-block-2026-12-28/',root);
const reference=new URL('tests/fixtures/css/references/c08-block-flow-v1.json',root);
const source='caf197670dadb46d47d0e8be95ce4beba662d0d13342210bdb433a3967db0d60';
const matrix=new URL('./font-cases.json',import.meta.url);
assert.equal(await sha256File(matrix),'ea20dce73c517ff3bd67cd834947c75ef892e6bcbc22f34104455cedd37337de');
const cases=read(matrix);
const {fixture,observations}=read(reference);
assert.equal(await sha256File(reference),source);
for(const key of ['html','inventory']){
  assert.equal(await sha256File(new URL(fixture[key+'Path'],root)),fixture[key+'Sha256']);
}
const [mode,path]=process.argv.slice(2);
assert.ok(path && ['--verify','--capture'].includes(mode));
const output=resolve(path);

async function capture(){
  const chromiumPath=await findChromiumExecutable();
  const sha256=await sha256File(chromiumPath);
  const profiles=[];
  for(const {name,families} of cases){
    const runs=[];
    const {captureResult,browserFlags}=await runChromiumPage({chromiumPath,onPage:async({page,browserVersion})=>{
      await prepare(page,browserVersion);
      if(Object.keys(families).length)await page.send('Page.setFontFamilies',{fontFamilies:families});
      for(const dpr of [1,2]){
        const result=await observe(page,dpr);
        const language=await page.send('Runtime.evaluate',{expression:'document.documentElement.lang'});
        runs.push({name,families,dpr,lang:language.result.value,result});
      }
      return browserVersion;
    }});
    profiles.push({browser:{captureResult,browserFlags,sha256},runs});
  }
  writeFileSync(output,JSON.stringify({source,profiles},null,2)+'\n',{flag:'wx'});
}
if(mode==='--capture')await capture();

// 기준 파일을 바꾸지 않고 별도 사본에만 각 실험의 기대값을 적용한다.
const baseline=read(new URL('web/browser.json',historical));
const affected=['root','group','first','second','hidden','hidden-child','last'];
const strict=readFileSync(new URL('results.jsonl',historical),'utf8').trim().split('\n').map(line=>JSON.parse(line));
for(const platform of ['android','ios']){
  for(const dpr of [1,2]){
    const rows=strict.filter(row=>row.platform===platform && row.dpr===dpr);
    assert.equal(rows.length,1);
    assert.equal(rows[0].strict,'실패');
    const nodes=observations[dpr-1].nodes;
    assert.deepEqual(rows[0].changes,affected.map(id=>[
      id,'font-family',nodes.find(node=>node.id===id).properties['font-family'],'serif',
    ]));
  }
}

function verify(data){
  assert.equal(data.source,source);
  assert.equal(data.profiles.length,cases.length);
  for(const [i,{name,families}] of cases.entries()){
    const {browser,runs}=data.profiles[i];
    assert.deepEqual(browser,baseline);
    assert.equal(runs.length,2);
    for(const dpr of [1,2]){
      const expected=structuredClone(observations[dpr-1]);
      for(const node of expected.nodes){
        if(families.standard && affected.includes(node.id)){
          node.properties['font-family']=families.standard;
        }
      }
      assert.deepEqual(runs[dpr-1],{name,families,dpr,lang:'en',result:expected});
    }
  }
}
const data=read(output);
verify(data);
const corrupt=[
  p=>p.pop(),
  p=>p.reverse(),
  p=>p[1].browser.sha256='',
  p=>p[4].runs.pop(),
  p=>p[4].runs.reverse(),
  p=>p[0].runs[0].lang='ko',
  p=>p[1].runs[0].families.serif='Georgia',
  p=>p[2].runs[0].result.environment.locale='ko-KR',
  p=>p[2].runs[1].result.viewport.deviceScaleFactor=1,
  p=>p[2].runs[0].result.nodes.pop(),
  p=>p[2].runs[1].result.nodes[1].properties['font-family']='Helvetica',
  p=>p[3].runs[0].result.nodes[2].properties['font-family']='Georgia',
  p=>p[3].runs[1].result.nodes[0].properties.color='red',
  p=>p[3].runs[0].result.nodes[7].rect.width=1,
  p=>p[4].runs[0].result.nodes[0].properties['font-family']='Georgia',
];
for(const [i,node] of observations[0].nodes.entries()){
  if(affected.includes(node.id)){
    corrupt.push(p=>p[2].runs[0].result.nodes[i].properties['font-family']=node.properties['font-family']);
  }
}
for(const mutate of corrupt){
  const copy=structuredClone(data);
  mutate(copy.profiles);
  assert.throws(()=>verify(copy),{name:'AssertionError'});
}
console.log(JSON.stringify({profiles:cases.length,observations:cases.length*2,affected,rejected:corrupt.length}));
