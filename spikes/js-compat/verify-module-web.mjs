import { localBrowser } from '../../packages/cli/scripts/browser-session.mjs';
import assert from 'node:assert/strict';
import { mkdtemp } from 'node:fs/promises';
import { rmSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { buildCases } from './module-fixtures.mjs';

const files = new Map();
const root = await mkdtemp(join(tmpdir(), 'spinon-module-web-'));
const server = createServer((request, response) => {
  const file = files.get(request.url);
  if (!file) return response.writeHead(404).end();
  const type = request.url.endsWith('/') ? 'text/html' : 'text/javascript';
  response.writeHead(200, { 'Content-Type': type + '; charset=utf-8' }).end(file);
});

try {
  await buildCases(root, files);
} finally {
  rmSync(root, {recursive:true,force:true});
}

await localBrowser('spinon-module', server, '/raw/', async browser => {
  console.log((await browser('eval', 'navigator.userAgent')).trim());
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
});
for (const tool of ['vite','rspack']) {
  await localBrowser('spinon-module', server, '/' + tool + '/', async browser => {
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
  });
}
