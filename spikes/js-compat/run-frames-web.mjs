import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const run = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', 'spinon-j04-' + process.pid, ...args], { timeout: 20000, encoding: 'utf8' });
const source = readFileSync(new URL('frames.js', import.meta.url), 'utf8');
try {
  run('open', 'about:blank');
  run('eval', 'globalThis.faults=[]; addEventListener("error",e=>{faults.push(e.error.message);e.preventDefault()})');
  for (let i = 0; i < 3; ++i) {
    run('eval', 'faults.length=0; ' + source);
    run('wait', '--fn', 'frameCheck.done===true');
    const result = JSON.parse(run('eval', '({ua:navigator.userAgent,...frameCheck,faults})'));
    console.log(JSON.stringify(result));
    assert.deepEqual(result.events, ['invalid', 'sync', 'first', 'micro', 'last', 'next']);
    assert.deepEqual(result.faults, ['frame-example']);
    const [a, b, c] = result.times;
    assert.ok(a >= 0 && a === b && c > b);
  }
} finally {
  run('close');
}
