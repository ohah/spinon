import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const name = process.argv[2];
assert.ok(/^[a-z-]+$/.test(name));
const run = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
  ['--session', 'spinon-js-' + process.pid, ...args], {timeout: 30000, encoding: 'utf8'});
const source = readFileSync(new URL(name + '.js', import.meta.url), 'utf8');
try {
  run('open', 'about:blank');
  run('eval', source);
  if (['abort','fetch'].includes(name))
    run('wait', '--fn', 'typeof globalThis[' + JSON.stringify(name + 'Check') + '] === "string"');
  const result = JSON.parse(run('eval', 'JSON.parse(globalThis[' + JSON.stringify(name + 'Check') + '])'));
  assert.ok(Array.isArray(result) && result.length);
  console.log(JSON.stringify(result));
} finally {
  run('close');
}
