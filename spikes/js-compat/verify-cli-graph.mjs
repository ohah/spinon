import { localBrowser } from '../../packages/cli/scripts/browser-session.mjs';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { createServer } from 'node:http';
import { rmSync } from 'node:fs';
import { mkdtemp, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { compile } from '../../packages/cli/src/bundle.mjs';

const [bin,devices,simulator,emulator] = process.argv.slice(2);
const webOnly = bin === '--web-only' && process.argv.length === 3;
if (!webOnly) assert.ok(bin && devices && simulator && /^emulator-[0-9]+$/.test(emulator));
const cli = fileURLToPath(new URL('../../packages/cli/src/main.mjs', import.meta.url));
const root = await mkdtemp(join(tmpdir(), 'spinon-cli-graph-'));
const project = join(root,'app');
const removeProject = () => rmSync(root,{recursive:true,force:true});
const session = 'spinon-graph-' + randomUUID();
const remote = '/data/local/tmp/' + session;
const run = (cmd,...args) => execFileSync(cmd,args,{encoding:'utf8',timeout:30000,stdio:'pipe'}).trim();
const adb = (...args) => run('adb','-s',emulator,...args);
const pages = new Map();
const server = createServer((req,res)=>{
  if (!pages.has(req.url)) return res.writeHead(404).end();
  const type = req.url.endsWith('/') ? 'text/html' : 'text/javascript';
  res.writeHead(200,{'Content-Type':type+'; charset=utf-8'}).end(pages.get(req.url));
});

let created = false;
try {
  run(process.execPath,cli,'create',project);
  await writeFile(join(project,'App.jsx'),`import { useState } from 'react';
export default function App() {
  const [value, update] = useState(0);
  return <button onClick={async () => {
    const { next } = await import('./step.js');
    update(n => next(n));
  }}>{value}</button>;
}
`);
  await writeFile(join(project,'step.js'),`globalThis.calls = (globalThis.calls || 0) + 1;
export const next = n => n + 1;
`);
  // 모바일 실행 파일을 올리기 전에 두 웹 검사의 종료를 확인한다.
  for (const tool of ['vite','rspack']) {
    const {files} = await compile(project,'web','production',tool,true);
    pages.set('/'+tool+'/', '<!doctype html><main id="app"></main><script type="module" src="./app.js"></script>');
    for (const [key,data] of Object.entries(files)) if (key.endsWith('.js')) pages.set('/'+tool+'/'+key,data);
    await localBrowser('spinon-graph', server, '/' + tool + '/', async browser => {
      await browser('wait','button');
      console.log(tool,(await browser('eval','navigator.userAgent')).trim());
      const state = async () => JSON.parse(await browser('eval',
        '[document.querySelector("button").textContent,globalThis.calls ?? null]'));
      const trace = [await state()];
      for (const n of [1,2]) {
        await browser('click','button');
        await browser('wait','--fn','document.querySelector("button").textContent === "'+n+'"');
        trace.push(await state());
      }
      assert.deepEqual(trace,[['0',null],['1',1],['2',1]]);
      console.log(tool,'chrome',JSON.stringify(trace));
    }, removeProject);
  }
  if (!webOnly) await mobile();
} finally {
  try {
    if (created) adb('shell','rm','-r',remote);
  } finally {
    removeProject();
  }
}

async function mobile() {
  adb('shell','mkdir',remote);
  created = true;
  adb('push',join(bin,'android-session'),remote+'/runner');
  adb('shell','chmod','700',remote+'/runner');
  for (const tool of ['vite','rspack']) {
    for (const platform of ['ios','android']) {
      const out = join(root,tool+'-'+platform);
      const built = JSON.parse(run(process.execPath,cli,'graph','--platform',platform,'--project',project,
        '--bundler',tool,'--app-id','net.example.app','--runtime-id','runtime:test','--out',out,'--json'));
      assert.ok(built.ok && built.data.chunks>=2);
      const read = JSON.parse(run(process.env.SPINON_GRAPH_BIN || 'spinon-graph',out,'net.example.app',platform,
        platform==='ios' ? 'arm64' : 'arm64-v8a','runtime:test'));
      assert.equal(read.snapshotId,built.data.snapshotId);
      assert.ok(read.imports.some(([,kind])=>kind==='dynamic'));
      console.log(tool,platform,JSON.stringify(read));
      if (platform==='android') adb('push',out,remote+'/'+tool);
      const result = platform==='ios' ? run('xcrun','simctl','--set',devices,'spawn',simulator,
        join(bin,'ios-session'),'--react-graph',out) :
        adb('shell',remote+'/runner','--react-graph',remote+'/'+tool);
      assert.equal(result,'platform='+platform+' values=0,1,2 lazy=once retained=ok');
      console.log(tool,result);
    }
  }
}
