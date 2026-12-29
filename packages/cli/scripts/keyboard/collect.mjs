// 전용 AVD와 Simulator에서만 실행한다. 입력기 덤프에서 현재 앱의 편집기 힌트만 남긴다.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from '../record-host.mjs';
import {digest} from '../../src/graph-files.mjs';
import {simctl} from '../../src/common.mjs';

const args=process.argv.slice(2);
const enter=args[0]==='--enter';
if(enter)args.shift();
const [path,bundler,platform,id,socket]=args;
assert.ok(path&&['vite','rspack'].includes(bundler)&&['web','android','ios'].includes(platform));
const web=platform==='web',android=platform==='android';
if(android)assert.match(id,/^emulator-\d+$/);
if(platform==='ios'){
  assert.ok(socket&&process.env.SPINON_SIM_DEVICE_SET);
  assert.match(id,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
  assert.ok(!execFileSync('xcrun',[...simctl,'listapps',id],{encoding:'utf8',stdio:'pipe'}).includes('dev.spinon.preview.'));
}
const root=resolve(path),app=join(root,'app'),out=join(root,'out');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n',{flag:'wx'});
writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
const source={};
for(const name of ['App.jsx','App.css']){
  const bytes=readFileSync(new URL(enter&&name==='App.jsx'?'Enter.jsx':name,import.meta.url));
  writeFileSync(join(app,name),bytes);
  source[name]=digest(bytes);
}
const cli=fileURLToPath(new URL('../../src/main.mjs',import.meta.url));
const {data}=JSON.parse(execFileSync(process.execPath,[cli,'build','--project',app,'--platform',platform,
  '--bundler',bundler,'--out',out,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']}));
const load=name=>readFileSync(join(out,name));
for(const file of data.files)assert.equal(digest(load(file.name)),file.sha256);
const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
const center=({frame:{x,y,width,height}})=>[x+width/2,y+height/2].map(n=>String(Math.round(n)));
function editor(appId){
  const dump=host.android('dumpsys','input_method');
  const current=dump.split('curEditorInfo')[1]?.split('\n').slice(0,6).join('\n')||'';
  const flags=/inputType=0x([\da-f]+) imeOptions=0x([\da-f]+)/i.exec(current);
  assert.ok(flags&&current.includes('packageName='+appId),'현재 앱의 입력기 정보');
  return {type:parseInt(flags[1],16),action:parseInt(flags[2],16)&255,shown:dump.includes('mInputShown=true')};
}
try {
  const device=await host.start();
  save('build',{device,platform,bundler,files:data.files,source});
  async function observe(prefix){
    for(let attempt=0;attempt<15;attempt++){
      await sleep(attempt?350:640);
      const rows=host.observe('Keyboard',{focus:true});
      const input=rows.find(row=>row.label==='Code');
      const next=rows.find(row=>row.label==='Next');
      const status=rows.find(row=>row.label?.startsWith(prefix));
      if(input&&next&&status)return {input,next,status};
    }
    throw Error('입력란 대기 '+prefix);
  }
  if(web){
    await observe('0 default');
    host.evaluate('Boolean(window.firstField=document.querySelector("input"))');
  }
  for(let i=0;i<10;i++){
    let state=await observe(i+' ');
    // 첫 전환은 입력 도중에 일어난다. 버튼을 누른 다음부터는 편집기를 다시 연다.
    if(i!==1){
      host.tap(...center(state.input));
      state=await observe(i+' ');
    }
    if(web){
      state.dom=host.evaluate('(()=>{const el=document.querySelector("input");return {same:el===window.firstField,focused:document.activeElement===el,mode:el.inputMode,attr:el.getAttribute("inputmode")}})()');
      if(enter)state.dom.enter=host.evaluate('(()=>{const el=document.querySelector("input");return {hint:el.enterKeyHint,attr:el.getAttribute("enterkeyhint")}})()');
    }else if(android)state.editor=editor(device.app);
    const file=join(root,i+'.png');
    host.capture(file);
    save(i,{...state,png:digest(readFileSync(file))});
    console.log(platform,i,state.status.label,state.editor??state.dom??state.input.value);
    if(!i){
      if(android)host.android('input','text','73');
      else if(web)await host.type();
      else {
        const {PATH,USER,HOME,TMPDIR}=process.env;
        execFileSync(process.env.IDB||'idb',['--companion',socket,'ui','text','73'],
          {env:{PATH,USER,HOME,TMPDIR},stdio:'pipe',timeout:15000});
      }
    }else if(i<9)host.tap(...center(state.next));
  }
} finally {await host.close();}
