import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync,readFileSync,writeFileSync,copyFileSync } from 'node:fs';
import { join,resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { browser,mobile } from './record-host.mjs';
import { inspectDependencies } from './framework-dependencies.mjs';
import { digest } from '../src/graph-files.mjs';

const [dir,android,ios,socket,bundler='vite']=process.argv.slice(2);
assert.ok(dir && socket && process.env.SPINON_SIM_DEVICE_SET && ['vite','rspack'].includes(bundler));
assert.match(android,/^emulator-\d+$/);
assert.match(ios,/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i);
const root=resolve(dir);
mkdirSync(root,{mode:0o700});
const cli=fileURLToPath(new URL('../src/main.mjs',import.meta.url));
const run=(...args)=>JSON.parse(execFileSync(process.execPath,[cli,...args,'--json'],
  {stdio:['ignore','pipe','inherit'],encoding:'utf8'})).data;
const app=join(root,'app');
run('create',app,'--renderer','document');
copyFileSync(new URL('./scheduler-input.jsx',import.meta.url),join(app,'App.jsx'));
copyFileSync(new URL('../examples/record/App.css',import.meta.url),join(app,'App.css'));

for (const [platform,id] of [['web'],['android',android],['ios',ios]]) {
  const web=platform==='web',out=join(root,platform);
  const result=run('build','--bundler',bundler,'--platform',platform,'--project',app,'--out',out);
  const load=name=>readFileSync(join(out,name));
  for (const file of result.files) assert.equal(digest(load(file.name)),file.sha256);
  const map=JSON.parse(load('app.js.map'));
  const deps=inspectDependencies('react',JSON.parse(load('report.json')),map);
  const source='vendor/scheduler/cjs/scheduler.production.js';
  assert.deepEqual(deps.mapped.filter(file=>file.endsWith('/scheduler.production.js')),[source]);
  const scheduler=map.sourcesContent[map.sources.indexOf(source)];
  assert.ok(scheduler.includes('new MessageChannel()') &&
    scheduler.includes('localSetTimeout(performWorkUntilDeadline, 0)') &&
    scheduler.includes('localPerformance.now()'));
  const output=(name,value)=>writeFileSync(join(root,platform+'-'+name+'.json'),JSON.stringify(value,null,2)+'\n');
  output('build',{bundler,platform,files:result.files,dependencies:deps,scheduler:digest(scheduler)});
  const host=web?await browser(load):mobile(platform,out,JSON.parse(load('preview.json')),id,socket);
  try {
    await host.start();
    let buttons;
    async function capture(stage,status,enabled) {
      let rows;
      for(let i=0;i<20;i++) {
        await sleep(250);
        rows=host.observe();
        if(rows.some(r=>r.label===status || r.label?.startsWith('실패 '))) break;
      }
      output(stage,{bundler,platform,rows});
      host.capture(join(root,platform+'-'+stage+'.png'));
      const labels=rows.map(r=>r.label);
      assert.ok(labels.includes(web?'웹 채널':'모바일 타이머'),labels.join('|'));
      assert.ok(labels.includes(status),labels.join('|'));
      buttons=['시작','입력','완료'].map(s=>rows.find(r=>r.label===s &&
        (r.tag==='button'||r.role?.endsWith('Button'))));
      assert.deepEqual(buttons.map(b=>b?.enabled),enabled);
      console.log(platform,stage,status);
    }
    function tap(i) {
      assert.ok(buttons[i].enabled);
      const {x,y,width,height}=buttons[i].frame;
      host.tap(...[x+width/2,y+height/2].map(n=>String(Math.round(n))));
    }
    await capture('initial','준비 입력 0 완료 0',[true,false,false]);
    for(let n=1;n<=2;n++) {
      tap(0);
      await capture(n+'-pending','전환 중 입력 '+(n-1)+' 완료 '+(n-1),[false,true,false]);
      tap(1);
      await capture(n+'-input','전환 중 입력 '+n+' 완료 '+(n-1),[false,true,true]);
      tap(2);
      await capture(n+'-done','준비 입력 '+n+' 완료 '+n,[true,false,false]);
    }
  } finally {host.close();}
}
