import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { mkdtemp, rm } from 'node:fs/promises';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { promisify } from 'node:util';
import { buildCases } from './module-fixtures.mjs';

const session = 'spinon-' + randomUUID().slice(0, 8);
const files = new Map();
const root = await mkdtemp(join(tmpdir(), 'spinon-module-web-'));
const server = createServer((request, response) => {
  const file = files.get(request.url);
  if (!file) return response.writeHead(404).end();
  const type = request.url.endsWith('/') ? 'text/html' : 'text/javascript';
  response.writeHead(200, { 'Content-Type': type + '; charset=utf-8' }).end(file);
});
async function browser(...args) {
  const result = await promisify(execFile)(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, ...args], { timeout: 30000 });
  return result.stdout.trim();
}

try {
  await buildCases(root, files);
  await new Promise((resolve,reject) => server.once('error',reject).listen(0, '127.0.0.1', resolve));
  const url = 'http://127.0.0.1:' + server.address().port;
  await browser('open', url + '/raw/');
  console.log(await browser('eval', 'navigator.userAgent'));
  const result = JSON.parse(await browser('eval', `(async () => {
    const before = order.join();
    const first = await run();
    const second = await run();
    const errors = await Promise.allSettled([bad(), bad()]);
    return [before, first, second, mainUrl === location.href + 'main.mjs',
      lazyUrl === location.href + 'lazy.mjs', badCount, errors[0].reason === errors[1].reason,
      errors[0].reason.message];
  })()`));
  const trace = [true,'한글',true,42,'shared,main,lazy'];
  assert.deepEqual(result, ['shared,main',trace,trace,true,true,1,true,'lazy-failed']);
  console.log('chrome=' + JSON.stringify(result));
  for (const tool of ['vite','rspack']) {
    await browser('open', url + '/' + tool + '/');
    await browser('wait', 'button');
    const state = async () => JSON.parse(await browser('eval',
      '[document.querySelector("button").textContent, order.join()]'));
    const history = [await state()];
    for (let click = 1; click <= 2; click++) {
      await browser('click', 'button');
      await browser('wait','--fn', 'document.querySelector("button").textContent === "열기' + click + '"');
      history.push(await state());
    }
    assert.deepEqual(history, [['대기','main'],['열기1','main,lazy'],['열기2','main,lazy']]);
    console.log(tool + '=' + JSON.stringify(history));
  }
} finally {
  if (server.listening) await browser('close').catch(() => {});
  server.close();
  await rm(root, {recursive:true,force:true});
}
