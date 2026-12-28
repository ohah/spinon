import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {randomUUID} from 'node:crypto';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from './record-host.mjs';
import {simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler,kind]=process.argv.slice(2);
assert.ok(dir&&socket&&process.env.SPINON_SIM_DEVICE_SET&&['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
assert.ok(['collections','tokens','text','selectors'].includes(kind));
const root=resolve(dir),app=join(root,'app');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
const {PATH,USER,HOME,TMPDIR}=process.env;
const opts={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const source=readFileSync(new URL('./dom/'+kind+'.js',import.meta.url),'utf8');
const session='dom-'+randomUUID();
const agent=(...args)=>execFileSync(process.env.AGENT_BROWSER_BIN||'agent-browser',['--session',session,...args],opts);
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n');
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
let reference;
try {
  agent('open','about:blank');
  const html='<main id="app"><div></div></main>';
  // about:blank의 기본 호환 모드에서는 클래스와 ID가 대소문자를 무시한다.
  const markup=JSON.stringify('<!doctype html>'+html);
  const mode=agent('eval','document.open();document.write('+markup+');document.close();document.compatMode');
  assert.equal(JSON.parse(mode),'CSS1Compat');
  const code='(async()=>{'+source+'\nconst result=compareDom();await new Promise(done=>setTimeout(done,20));result.later();return {browser:navigator.userAgent,checks:result.checks};})()';
  reference=JSON.parse(agent('eval',code));
  assert.ok(reference.checks.length);
  save('chrome',reference);
} finally {agent('close');}
writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
copyFileSync(new URL('../examples/record/App.css',import.meta.url),join(app,'App.css'));
const template=readFileSync(new URL('./dom/compare.jsx',import.meta.url),'utf8');
const input=template.replace('// CHECKS',()=>source).replace('/* ORACLE */[]',()=>JSON.stringify(reference.checks));
writeFileSync(join(app,'App.jsx'),input);
for(const [platform,id] of [['web'],['android',android],['ios',ios]]){
  const web=platform==='web',out=join(root,platform);
  const {data}=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--platform',platform,
    '--bundler',bundler,'--out',out,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']}));
  const load=file=>readFileSync(join(out,file));
  for(const file of data.files) assert.equal(digest(load(file.name)),file.sha256);
  if(platform==='ios') assert.ok(!execFileSync('xcrun',[...simctl,'listapps',id],opts).includes('dev.spinon.preview.'));
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    save(platform+'-build',{device,bundler,files:data.files,source:digest(source),input:digest(input)});
    async function capture(stage,message){
      let rows;
      for(let i=0;i<24;i++){
        await sleep(i?300:600);
        rows=host.observe('문서 확인');
        if(rows.some(r=>r.label===message||r.label?.startsWith('실패'))) break;
      }
      const name=platform+'-'+stage;
      save(name,rows);
      host.capture(join(root,name+'.png'));
      console.log(platform,stage,rows.map(x=>x.label).filter(Boolean).join('|'));
      assert.ok(rows.some(r=>r.label===message));
      const buttons=rows.filter(r=>r.tag==='button'||r.role?.endsWith('Button'));
      assert.equal(buttons.length,1);
      assert.ok(buttons[0].enabled);
      return buttons[0].frame;
    }
    let button=await capture('initial','대기');
    for(const n of [1,2]) {
      const {x,y,width,height}=button;
      host.tap(...[x+width/2,y+height/2].map(v=>String(Math.round(v))));
      button=await capture('run'+n,'일치 '+reference.checks.length+' · '+n+'회');
    }
  } finally {await host.close();}
}
