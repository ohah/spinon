import {spawnSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {isDeepStrictEqual} from 'node:util';
import {catalog,fingerprint} from './catalog.mjs';
import pinned from './records.json' with {type:'json'};

const root=fileURLToPath(new URL('../../',import.meta.url));
const flags=process.argv.slice(2);
const json=flags.includes('--json');
const strict=flags.includes('--strict');
const labels={pass:'통과',fail:'실패',partial:'부분 검증',blocked:'판정 차단',na:'해당 없음'};
const version='0.1.0-draft';

function error(message){
  if(json)console.log(JSON.stringify({version,error:message}));
  else console.error(message);
  process.exitCode=1;
}

function verify({id,paths,commands,results,scope}){
  const row={id,paths};
  let files=0;
  for(const path of paths){
    try{
      const actual=fingerprint(join(root,path));
      if(!isDeepStrictEqual(actual,pinned[path]))return {...row,error:'기록 수 또는 해시 불일치',path};
      files+=actual.files;
    }catch{
      return {...row,error:'기록을 읽을 수 없음',path};
    }
  }
  for(const [script,...args] of commands){
    const child=spawnSync(process.execPath,[script,...args],{
      cwd:root,encoding:'utf8',timeout:180000,maxBuffer:4*1024*1024,stdio:['ignore','pipe','pipe']});
    if(child.status!==0){
      if(!json)process.stderr.write((child.stderr||child.error?.message||'').slice(-1500)+'\n');
      return {...row,error:'검사기 실패',script,args,status:child.status,signal:child.signal};
    }
    // 예상한 불일치가 사라졌을 때도 카탈로그가 이전 실패를 계속 표시하면 안 된다.
    if(id==='SC-CSS-001'&&child.stdout!==readFileSync(join(root,paths[0],'results.jsonl'),'utf8')){
      return {...row,error:'CSS 세부 판정 변경',script};
    }
  }
  return {...row,files,checks:commands.length,results,scope};
}

function run(){
  if(flags.some(s=>!['--json','--strict'].includes(s))||new Set(flags).size!==flags.length)
    return error('사용법은 bun run test:conformance [--strict] [--json] 입니다.');
  const scenarios=readFileSync(join(root,'spec/0009-conformance-scenarios.md'),'utf8');
  const ids=Array.from(scenarios.matchAll(/^#{2,3} (SC-[A-Z0-9]+-\d+) /gm),m=>m[1]);
  if(!isDeepStrictEqual(ids,catalog.map(x=>x.id))||!isDeepStrictEqual(Object.keys(pinned).sort(),catalog.flatMap(x=>x.paths).sort()))
    return error('명세의 시나리오와 검사기 또는 기록 목록이 다릅니다.');
  const rows=catalog.map(verify);
  const counts=Object.fromEntries(Object.keys(labels).map(k=>[k,0]));
  for(const row of rows)for(const result of Object.values(row.results??{}))counts[result]++;
  const reproduced=rows.every(row=>!row.error);
  const conformant=reproduced?!(counts.fail||counts.partial||counts.blocked):null;
  const summary={version,mode:'replay',strict,reproduced,conformant,counts,rows};
  if(json)console.log(JSON.stringify(summary));
  else{
    console.log('저장된 기록 재검사 · '+version+' · 기기 입력은 실행하지 않음');
    console.log('시나리오\t웹 / Android / iOS');
    for(const row of rows){
      const info=row.error?row.error+' '+(row.path??row.script):
        Object.values(row.results).map(x=>labels[x]).join(' / ')+' · '+row.scope;
      console.log(row.id+'\t'+info);
    }
    console.log('기록 재현 '+(reproduced?'성공':'실패')+' · 전체 적합성 '+(conformant===null?'판정 불가':conformant?'충족':'미충족'));
  }
  process.exitCode=!reproduced?1:strict&&!conformant?2:0;
}

run();
