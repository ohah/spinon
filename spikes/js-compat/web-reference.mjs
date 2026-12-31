import { browserSession, localBrowser } from '../../packages/cli/scripts/browser-session.mjs';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import assert from 'node:assert/strict';

const name = process.argv[2];
assert.ok(/^[a-z-]+$/.test(name));
const source = readFileSync(new URL(name + '.js', import.meta.url), 'utf8');
async function observe(run) {
  if (name === 'crypto') assert.equal((await run('eval','window.isSecureContext')).trim(),'true');
  await run('eval', source);
  if (['abort','fetch','binary','streams'].includes(name))
    await run('wait', '--fn', 'typeof globalThis[' + JSON.stringify(name + 'Check') + '] === "string"');
  const result = JSON.parse(await run('eval', 'JSON.parse(globalThis[' + JSON.stringify(name + 'Check') + '])'));
  assert.ok(Array.isArray(result) && result.length);
  console.log(JSON.stringify(result));
}

if (name === 'crypto') {
  const server = createServer((req, res) => {
    res.writeHead(200, {'Content-Type':'text/html', 'Cache-Control':'no-store'});
    res.end('<!doctype html><title>Spinon</title>');
  });
  await localBrowser('spinon-js', server, '/', observe);
} else {
  await browserSession('spinon-js', () => ['open', 'about:blank'], observe);
}
