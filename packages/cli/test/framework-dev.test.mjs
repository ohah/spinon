import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { SourceMap } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const cli = fileURLToPath(new URL('../src/main.mjs',import.meta.url));
for (const bundler of ['vite','rspack']) for (const framework of ['vue','svelte']) {
  test(bundler+' '+framework+' 개발 서버의 스타일 교체, 구문 오류 격리와 전체 재시작',async t=>{
    const root = mkdtempSync(join(tmpdir(),'spinon-framework-'));
    t.after(()=>rmSync(root,{force:true,recursive:true}));
    const project = join(root,'app');
    execFileSync(process.execPath,[cli,'create',project,'--framework',framework]);
    const file = 'App.'+framework;
    const entry = join(project,file);
    const source = readFileSync(entry,'utf8');
    const child = spawn(process.execPath,[cli,'dev','--project',project,'--bundler',bundler,'--json'],
      {stdio:['ignore','pipe','inherit']});
    const exit = once(child,'exit');
    t.after(async ()=>{
      if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM');
      await exit;
    });
    const events = [];
    createInterface({input:child.stdout}).on('line',line=>events.push(JSON.parse(line).data));
    async function wait(type,generation) {
      for (let i=0;i<300;i++) {
        const event = events.find(e=>e?.type===type && e.generation===generation);
        if (event) return event;
        if (child.exitCode !== null) break;
        await sleep(50);
      }
      assert.fail(JSON.stringify({type,generation,events}));
    }
    assert.equal((await wait('built',1)).bundler,bundler);
    const {url} = await wait('ready',1);
    const get = async path=>(await fetch(url+path)).text();
    const token = (await get('')).match(/\/frame\/([a-f0-9]{32})\//)[1];
    const styles = async ()=>JSON.parse(await get('style/'+token));
    const status = async ()=>JSON.parse(await get('status/'+token));
    const old = await get('app.js');
    const css = 'button { background: #057a42; }';
    writeFileSync(join(project,'App.css'),css);
    await wait('style-available',2);
    assert.deepEqual(await styles(),{base:1,generation:2,css});
    writeFileSync(entry,source+'<div>');
    assert.equal((await wait('build-error',2)).file,file);
    assert.equal((await status()).error.file,file);
    assert.ok(await get('app.js')===old);
    writeFileSync(entry,source.replace('출석 기록','수정 완료'));
    await wait('reloaded',3);
    assert.deepEqual(await styles(),{base:3,generation:3,css});
    assert.deepEqual(await status(),{generation:3,error:null});
    assert.ok((await get('app.js')).includes('수정 완료'));
    assert.ok(!events.some(e=>e?.type?.startsWith('refresh-')));
    // 스크립트 원본의 예외 위치가 문서 빌드 양쪽에서 일치하는지 확인한다.
    writeFileSync(entry,source.replace('\n',"\nthrow new Error('test');\n"));
    await wait('reloaded',4);
    const {compileFramework} = await import('../src/frameworks.mjs');
    for (const platform of ['web','android']) {
      const {code,map}=await compileFramework(project,platform,'development',framework,bundler);
      const lines=code.split('\n');
      const index=lines.findIndex(text=>/throw new Error\(['"]test['"]\)/.test(text));
      assert.ok(index>=0);
      const position=new SourceMap(JSON.parse(map)).findEntry(index,lines[index].indexOf('new Error'));
      assert.equal(position.originalSource,file);
      assert.equal(position.originalLine,1);
    }
  });
}
