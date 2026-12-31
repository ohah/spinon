import { browserSession } from '../../packages/cli/scripts/browser-session.mjs';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const source = readFileSync(new URL('frames.js', import.meta.url), 'utf8');
await browserSession('spinon-j04', () => ['open', 'about:blank'], async run => {
  await run('eval', 'globalThis.faults=[]; addEventListener("error",e=>{faults.push(e.error.message);e.preventDefault()})');
  for (let i = 0; i < 3; ++i) {
    await run('eval', 'faults.length=0; ' + source);
    await run('wait', '--fn', 'frameCheck.done===true');
    const result = JSON.parse(await run('eval', '({ua:navigator.userAgent,...frameCheck,faults})'));
    console.log(JSON.stringify(result));
    assert.deepEqual(result.events, ['invalid', 'sync', 'first', 'micro', 'last', 'next']);
    assert.deepEqual(result.faults, ['frame-example']);
    const [a, b, c] = result.times;
    assert.ok(a >= 0 && a === b && c > b);
  }
});
