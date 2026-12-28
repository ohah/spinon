import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {cpSync,copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {fileURLToPath} from 'node:url';
import {browser,mobile} from './record-host.mjs';
import {simctl} from '../src/common.mjs';
import {digest} from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const root=resolve(dir),app=join(root,'app');
mkdirSync(root,{mode:0o700});
cpSync(new URL('../examples/native/',import.meta.url),app,{recursive:true});
copyFileSync(new URL('./native-input.jsx',import.meta.url),join(app,'App.jsx'));
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,
  [cli,...args,'--project',app,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
const {PATH,USER,HOME,TMPDIR,IDB}=process.env;
const restricted={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,ios,...args],restricted);
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n');
const file=join(app,'notes.cpp'),source=readFileSync(file,'utf8');
writeFileSync(file,source.replace('android ','android-old ').replace('ios ','ios-old '));
const old=run('bindings','--out',join(app,'previous'));
writeFileSync(file,source);
const current=run('bindings','--out',join(app,'generated'));
assert.notEqual(old.id,current.id);
save('bindings',{old,current});
for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web',apple=platform==='ios',out=join(root,platform);
  const result=run('build','--bundler',bundler,'--platform',platform,'--out',out);
  const load=name=>readFileSync(join(out,name));
  for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  for(const name of ['app.js','app.js.map']) {
    const text=load(name).toString();
    assert.ok(text.includes(old.id) && text.includes(current.id) && !text.includes('spinon_module::run'));
  }
  if (apple) assert.ok(!sim('listapps').includes('dev.spinon.preview.'));
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    save(platform+'-build',{device,bundler,files:result.files});
    async function capture(stage,message) {
      let rows;
      for(let i=0;i<18;i++) {
        await sleep(i?280:500);
        rows=host.observe('모듈 호출');
        if(rows.some(row=>row.label===message || row.label?.startsWith('실패'))) break;
      }
      const name=platform+'-'+stage;
      save(name,rows);
      host.capture(join(root,name+'.png'));
      console.log(platform,stage,rows.map(row=>row.label).join('|'));
      assert.ok(rows.some(row=>row.label===message));
      const buttons=rows.filter(row=>row.tag==='button'||row.role?.endsWith('Button'));
      assert.equal(buttons.length,web?2:3);
      assert.ok(buttons.every(row=>row.enabled===(message!=='작업 중')));
      return rows;
    }
    let rows=await capture('initial','대기');
    function tap(label){
      const row=rows.find(item=>item.label===label);
      assert.ok(row?.enabled);
      const {x,y,width,height}=row.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    const title=web?'웹 대체 73':platform+' 메모 73';
    tap('표시');
    rows=await capture('format',title);
    tap('거절 검사');
    rows=await capture('reject',web?'웹 거절 4':'모바일 거절 25');
    if(!web) {
      tap('복귀 검사');
      rows=await capture('waiting','작업 중');
      if (apple) execFileSync(IDB||'idb',['--companion',socket,'ui','button','HOME'],restricted);
      else host.android('input','keyevent','3');
      await sleep(4800);
      if (apple) sim('launch',device.app);
      else host.android('am','start','-W','-n',device.app+'/dev.spinon.counter.SpinonActivity');
      rows=await capture('resume','재개');
    }
    tap('표시');
    await capture('again',title);
  } finally {host.close();}
}
