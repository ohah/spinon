import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {randomUUID,createHash} from 'node:crypto';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';

const [dir,android,ios,...flags]=process.argv.slice(2);
const inputs={
  '--element-media-edges':['element-media-edges.js',10],
  '--group-fields-edges':['group-fields-edges.js',11],
  '--group-declaration':['group-declaration.js',11,'기준 상자 선언 유지'],
  '--group-fields':['group-fields.js',29,'세부 조회 제공'],
  '--element-media':['element-media.js',19,'요소 매체 제공'],
  '--constructed':['constructed.js',23,'생성 제공'],
  '--adoption':['adoption.js',28],
  '--media':['media.js',17],
  '--edit':['edit.js',26,'편집 제공'],
  '--reentry':['reentry.js',4],
  '--declaration':['declaration.js',25,'선언 제공'],
  '--declaration-edges':['declaration-edges.js',9],
  '--nested':['nested.js',28,'중첩 제공'],
  '--nested-edges':['nested-edges.js',9],
};
const flag=flags.includes('--before'),modes=flags.filter(f=>f!=='--before');
assert.ok(flags.length===new Set(flags).size&&modes.length<=1);
const [fileName,count,first]=modes.length?inputs[modes[0]]:['lifecycle.js',26,'목록 제공'];
assert.ok(!flag||first);
const missing='행 0 '+JSON.stringify([first,false]);
assert.ok(dir&&/^emulator-\d+$/.test(android)&&/^[\da-f-]{36}$/i.test(ios));
const out=resolve(dir),file=name=>join(out,name);
mkdirSync(out,{mode:0o700});
const run=(cmd,...args)=>execFileSync(cmd,args,{encoding:'utf8',timeout:120000,stdio:'pipe'}).trim();
const hash=data=>createHash('sha256').update(data).digest('hex');
const html='<!doctype html><html lang="ko"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><style>p { width: 17px }</style></head><body><div id="box"></div></body></html>';
const source=readFileSync(new URL(fileName,import.meta.url),'utf8');
const session='spinon-sheets-'+randomUUID();
const agent=(...args)=>run(process.env.AGENT_BROWSER_BIN||'agent-browser','--session',session,...args);
let browser,rows;
try{
  agent('open','about:blank');
  assert.equal(JSON.parse(agent('eval','document.open();document.write('+JSON.stringify(html)+');document.close();document.compatMode')),'CSS1Compat');
  browser=JSON.parse(agent('eval','navigator.userAgent'));
  const probe='(()=>{'+source+'\nreturn compareSheets()})()';
  rows=JSON.parse(agent('eval',probe));
  assert.deepEqual(JSON.parse(agent('eval',probe)),rows);
  assert.equal(rows.length,count);
}finally {agent('close');}
const code='(()=>{'+source+'\nconst observed=compareSheets(),expected='+JSON.stringify(rows)+';'+
  'if(JSON.stringify(observed)!==JSON.stringify(expected)){'+
  'const i=expected.findIndex((r,i)=>JSON.stringify(observed[i])!==JSON.stringify(r));'+
  'throw Error("행 "+i+" "+JSON.stringify(observed[i]));}'+
  (fileName==='adoption.js'?'checkSheetLimits();':'')+'})()';
const literal=(key,s)=>{
  assert.ok(!s.includes(')SPINON"'));
  return 'static constexpr char '+key+'[] = R"SPINON('+s+')SPINON";\n';
};
writeFileSync(file('input.inc'),literal('kHtml',html)+literal('kRun',code));
try{run('bash','tools/css-reference/cssom-sheets/link.sh',out);}
catch(error){console.error(error.stderr);throw error;}
const report={browser,html,source:hash(source),input:hash(code),rows};
const adb=(...args)=>run('adb','-s',android,...args);
const sim=(...args)=>run('xcrun','simctl','--set',process.env.SPINON_SIM_DEVICE_SET,...args);
function check(platform,version,execute){
  let log;
  try{log=execute();}
  catch(e){
    console.error(platform,e.status,e.stdout,e.stderr);
    if(!flag)throw e;
    const message=e.stdout+' '+e.stderr;
    assert.ok(message.includes('검사 실패 1')&&message.includes(missing));
    log=missing;
  }
  if(flag)assert.equal(log,missing);
  else assert.equal(log,'검사 통과 1\n검사 통과 2');
  report[platform]={version,host:hash(readFileSync(file(platform))),log};
  console.log(platform,log);
}
const remote='/data/local/tmp/spinon-sheets-'+randomUUID();
try{
  adb('push',file('android'),remote);
  adb('shell','chmod','700',remote);
  check('android',adb('shell','getprop','ro.build.version.release'),()=>adb('shell',remote));
}finally{adb('shell','rm','-f',remote);}
check('ios',sim('getenv',ios,'SIMULATOR_RUNTIME_VERSION'),()=>sim('spawn',ios,file('ios')));
writeFileSync(file('report.json'),JSON.stringify(report,null,2)+'\n');
