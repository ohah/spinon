import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {copyFileSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs';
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
const mode=process.argv[7]??'body';
assert.ok(['body','session'].includes(mode));
const root=resolve(dir),app=join(root,'app');
mkdirSync(root,{mode:0o700});
mkdirSync(app);
writeFileSync(join(app,'spinon.json'),JSON.stringify({schemaVersion:1,renderer:'document',entry:'App.jsx'}));
copyFileSync(new URL('../examples/record/App.css',import.meta.url),join(app,'App.css'));
copyFileSync(new URL(mode==='body'?'./budget-input.jsx':'./session-bodies-input.jsx',import.meta.url),join(app,'App.jsx'));
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,
  [cli,...args,'--project',app,'--json'],{encoding:'utf8',stdio:['ignore','pipe','inherit']})).data;
const {PATH,USER,HOME,TMPDIR}=process.env;
const restricted={env:{PATH,USER,HOME,TMPDIR},timeout:30000,encoding:'utf8',stdio:'pipe'};
const sim=(action,...args)=>execFileSync('xcrun',[...simctl,action,ios,...args],restricted);
const save=(name,data)=>writeFileSync(join(root,name+'.json'),JSON.stringify(data,null,2)+'\n');
for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web',apple=platform==='ios',out=join(root,platform);
  const result=run('build','--bundler',bundler,'--platform',platform,'--out',out);
  const load=name=>readFileSync(join(out,name));
  for(const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  if (apple) assert.ok(!sim('listapps').includes('dev.spinon.preview.'));
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    const device=await host.start();
    save(platform+'-build',{device,bundler,files:result.files});
    async function capture(stage,message) {
      let rows;
      for(let i=0;i<18;i++) {
        await sleep(i?280:500);
        rows=host.observe('본문 한도');
        if(rows.some(row=>row.label===message || row.label?.startsWith('실패'))) break;
      }
      const name=platform+'-'+stage;
      save(name,rows);
      host.capture(join(root,name+'.png'));
      console.log(platform,stage,rows.map(row=>row.label).join('|'));
      assert.ok(rows.some(row=>row.label===message));
      const buttons=rows.filter(row=>row.tag==='button'||row.role?.endsWith('Button'));
      assert.equal(buttons.length,1);
      assert.ok(buttons.every(row=>row.enabled));
      return rows;
    }
    let rows=await capture('initial','대기');
    function tap(label){
      const row=rows.find(item=>item.label===label);
      assert.ok(row?.enabled);
      const {x,y,width,height}=row.frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    const expected=(web?'웹':'모바일')+' 완료 '+(mode==='body'?17:18);
    tap('확인');
    await capture('result',expected);
  } finally {host.close();}
}
