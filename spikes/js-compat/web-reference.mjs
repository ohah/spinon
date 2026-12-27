import { execFile } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { once } from 'node:events';
import { promisify } from 'node:util';
import assert from 'node:assert/strict';

const name = process.argv[2];
assert.ok(/^[a-z-]+$/.test(name));
const run = async (...args) => (await promisify(execFile)(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', 'spinon-js-' + process.pid, ...args], {timeout: 30000, encoding: 'utf8'})).stdout;
const source = readFileSync(new URL(name + '.js', import.meta.url), 'utf8');
let server;
try {
  let url = 'about:blank';
  if (name === 'crypto') {
    server = createServer((req,res) => {
      res.writeHead(200, {'Content-Type':'text/html', 'Cache-Control':'no-store'});
      res.end('<!doctype html><title>Spinon</title>');
    });
    server.listen(0,'127.0.0.1');
    await once(server,'listening');
    url = 'http://127.0.0.1:' + server.address().port + '/';
  }
  await run('open', url);
  if (server) assert.equal((await run('eval','window.isSecureContext')).trim(),'true');
  await run('eval', source);
  if (['abort','fetch','binary','streams'].includes(name))
    await run('wait', '--fn', 'typeof globalThis[' + JSON.stringify(name + 'Check') + '] === "string"');
  const result = JSON.parse(await run('eval', 'JSON.parse(globalThis[' + JSON.stringify(name + 'Check') + '])'));
  assert.ok(Array.isArray(result) && result.length);
  console.log(JSON.stringify(result));
} finally {
  server?.close();
  await run('close');
}
