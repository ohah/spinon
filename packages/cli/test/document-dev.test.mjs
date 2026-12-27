import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
for (const bundler of ['vite','rspack']) {
  test(bundler+' 문서 개발 서버가 정상 세대를 유지하고 스타일·이미지·JS 변경 후 복구한다',async t=>{
    const dir = mkdtempSync(join(tmpdir(),'spinon-document-dev-'));
    t.after(()=>rmSync(dir,{force:true,recursive:true}));
    const flags = bundler === 'vite' ? [] : ['--renderer','document'];
    const config = {schemaVersion:1,entry:'App.jsx'};
    if (!flags.length) config.renderer = 'document';
    writeFileSync(join(dir,'spinon.json'),JSON.stringify(config));
    const icon = join(dir,'icon.png');
    const png = size=>new URL('../../../assets/spinon-icon-'+size+'.png',import.meta.url);
    copyFileSync(png(192),icon);
    const css = join(dir,'App.css');
    const style = '/* <script src="./app.js"></script> */ body {color: red}';
    writeFileSync(css,style);
    const jsx = join(dir,'App.jsx');
    const code = "import image from './icon.png'; export default () => <div><img src={image}/><button>42</button></div>;";
    writeFileSync(jsx,code);
    const child = spawn(process.execPath,[cli,'dev','--project',dir,'--bundler',bundler,...flags,'--json'],
      {stdio:['ignore','pipe','inherit']});
    const exit = once(child,'exit');
    t.after(async ()=>{
      if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM');
      await exit;
    });
    const events = [];
    createInterface({input:child.stdout}).on('line',line=>events.push(JSON.parse(line)));
    async function wait(type,generation) {
      for (let i=0;i<250;i++) {
        const match = events.find(e=>e.data?.type===type && e.data.generation===generation);
        if (match) return match.data;
        if (child.exitCode !== null) break;
        await sleep(40);
      }
      assert.fail(JSON.stringify({type,generation,events}));
    }
    const {url} = await wait('ready',1);
    const get = async path=>(await fetch(url+path)).text();
    const initial = await get('');
    assert.ok(initial.includes(style));
    assert.equal(initial.split('<script src="/app.js"></script>').length,2);
    assert.ok(!initial.includes('X-Spinon-Number'));
    const reporter = initial.match(/\/frame\/[a-f0-9]{32}\//)[0];
    const stylesheet = () => get('style/'+reporter.split('/')[2]).then(JSON.parse);
    const status = () => get('status/'+reporter.split('/')[2]).then(JSON.parse);
    assert.deepEqual(await status(),{generation:1,error:null});
    const response = await fetch(new URL(reporter+'1',url),{method:'POST',
      headers:{origin:new URL(url).origin,'X-Spinon-Number':'42'}});
    assert.equal(response.status,200);
    const post = (body,page) => fetch(new URL(reporter.replace('frame','tree')+'1',url),{method:'POST',
      headers:{origin:new URL(url).origin,...(page ? {'X-Spinon-Page':page} : {})},body});
    const first = await (await post('open')).text();
    const active = await (await post('open')).text();
    const tree = JSON.stringify([3,[390,844],[0,8],[[1,0,'main',false,null],
      [2,1,'button',false,[[5,-2,140,60],null,null,null]]]]);
    assert.equal((await post(tree,first)).status,409);
    assert.equal((await post(tree,active)).status,200);
    assert.equal((await wait('document-frame',1)).count,2);
    assert.equal((await post(tree,active)).status,409);
    assert.equal((await post('x'.repeat(65537),active)).status,413);
    assert.equal((await post('[4]',active)).status,200);
    await wait('pending',1);
    writeFileSync(css,'</style>');
    assert.equal((await wait('build-error',1)).code,'PROJECT');
    assert.equal(await get(''),initial);
    assert.deepEqual(await status(),{generation:1,error:{code:'PROJECT',file:'App.css'}});
    writeFileSync(css,'body {color: blue}');
    await wait('reloaded',2);
    await wait('style-available',2);
    assert.deepEqual(await stylesheet(),{base:1,generation:2,css:'body {color: blue}'});
    assert.equal((await post(tree,active)).status,405);
    assert.ok((await get('')).includes('body {color: blue}'));
    const old = await get('app.js');
    copyFileSync(png(1024),icon);
    await wait('reloaded',3);
    assert.equal((await stylesheet()).base,3);
    const updated = await get('app.js');
    assert.ok(old !== updated);
    rmSync(icon);
    assert.equal((await wait('build-error',3)).code,'BUILD');
    assert.ok(await get('app.js') === updated);
    copyFileSync(png(192),icon);
    await wait('reloaded',4);
    const invalid = 'export const invalid = ;';
    writeFileSync(jsx,invalid);
    assert.equal((await wait('build-error',4)).code,'BUILD');
    assert.equal(await get('version'),'4');
    const issue = (await status()).error;
    assert.equal(issue.file,'App.jsx');
    assert.equal(issue.line,1);
    assert.equal(issue.column,invalid.indexOf(';')+1);
    assert.deepEqual(Object.keys(issue).sort(),['code','column','file','line']);
    writeFileSync(jsx,code);
    await wait('reloaded',5);
    assert.equal(await get('version'),'5');
    assert.deepEqual(await status(),{generation:5,error:null});
    await fetch(new URL(reporter+'5',url),{method:'POST',
      headers:{origin:new URL(url).origin,'X-Spinon-Diagnostic':'exception 0 0 0'}});
    assert.equal((await status()).error.code,'RUNTIME');
    assert.ok(!events.some(e=>e.data?.type==='frame'));
  });
}
