import assert from 'node:assert/strict';
import { execFile, execFileSync } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { createServer } from 'node:http';
import { mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { fileURLToPath } from 'node:url';
import { compile } from '../../packages/cli/src/bundle.mjs';

const [bin,devices,simulator,emulator] = process.argv.slice(2);
assert.ok(bin && devices && simulator && /^emulator-[0-9]+$/.test(emulator));
const cli = fileURLToPath(new URL('../../packages/cli/src/main.mjs', import.meta.url));
const root = await mkdtemp(join(tmpdir(), 'spinon-cli-graph-'));
const project = join(root,'app');
const session = 'spinon-graph-' + randomUUID();
const remote = '/data/local/tmp/' + session;
const run = (cmd,...args) => execFileSync(cmd,args,{encoding:'utf8',timeout:30000,stdio:'pipe'}).trim();
const adb = (...args) => run('adb','-s',emulator,...args);
const browser = async (...args) => (await promisify(execFile)(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', session, ...args], { timeout:30000 })).stdout.trim();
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
  await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
  adb('shell','mkdir',remote);
  created = true;
  adb('push',join(bin,'android-session'),remote+'/runner');
  adb('shell','chmod','700',remote+'/runner');
  for (const tool of ['vite','rspack']) {
    const {files} = await compile(project,'web','production',tool,true);
    pages.set('/'+tool+'/', '<!doctype html><main id="app"></main><script type="module" src="./app.js"></script>');
    for (const [key,data] of Object.entries(files)) if (key.endsWith('.js')) pages.set('/'+tool+'/'+key,data);
    await browser('open','http://127.0.0.1:'+server.address().port+'/'+tool+'/');
    await browser('wait','button');
    console.log(tool,await browser('eval','navigator.userAgent'));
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
} finally {
  if (server.listening) await browser('close').catch(()=>{});
  server.close();
  if (created) adb('shell','rm','-r',remote);
  await rm(root,{recursive:true,force:true});
}
