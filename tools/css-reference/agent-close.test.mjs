// 실제 브라우저 대신 응답을 늦출 수 있는 명령을 사용한다. 신호는 시험에서 만든 검사 프로세스에만 보낸다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as wait } from 'node:timers/promises';

const reference = fileURLToPath(new URL('.', import.meta.url));
const driver = `#!/usr/bin/env node
const fs = require('node:fs');
const file = name => require('node:path').join(__dirname, name);
const { interrupt, fail } = JSON.parse(fs.readFileSync(file('mode')));
const args = process.argv.slice(2);
const record = (...row) => fs.appendFileSync(file('log'), JSON.stringify(row) + '\\n');
const active = () => fs.existsSync(file('active')) ? [fs.readFileSync(file('active'), 'utf8')] : [];
if (args.join(' ') === 'session list --json') {
  record('list', ...active());
  console.log(JSON.stringify({ success:true, data:{ sessions:['other-session', ...active()] } }));
  process.exit(0);
}
if (args[0] !== '--session' || args[1] === 'other-session') throw Error('세션 누락');
const name = args[1];
const command = args.slice(2).find(arg => ['open','set','snapshot','eval','close'].includes(arg));
if (!command) throw Error('알 수 없는 명령');
record(command, name);
if (interrupt === command) {
  fs.writeFileSync(file('ready'), '');
  const start = Date.now();
  while (!fs.existsSync(file('release')) && Date.now() - start < 8000)
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 5);
  record('returned', name);
}
if (command === 'close') {
  if (active()[0] !== name) throw Error('다른 세션');
  fs.unlinkSync(file('active'));
} else {
  fs.writeFileSync(file('active'), name);
}
if (interrupt === command) fs.writeFileSync(file('done'), '');
if (command === fail) process.exit(3);
if (command === 'eval') console.log('invalid');
`;

async function exercise(t, name, { interrupt, signal, fail } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'spinon-css-agent-'));
  const tmp = join(dir, 'temp');
  mkdirSync(tmp);
  const file = entry => join(dir, entry);
  const agent = file('driver.cjs');
  writeFileSync(agent, driver, { mode: 0o700 });
  writeFileSync(file('mode'), JSON.stringify({ interrupt, fail }));
  const child = spawn(process.execPath, [join(reference, 'verify-' + name + '.mjs')], {
    env: { ...process.env, AGENT_BROWSER_BIN:agent, TMPDIR:tmp }, stdio:['ignore','ignore','pipe'],
  });
  let stderr = '';
  child.stderr.setEncoding('utf8').on('data', text => { stderr += text; });
  const exited = once(child, 'close');
  t.after(async () => {
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
    await exited;
    rmSync(dir, { recursive:true, force:true });
  });
  if (interrupt) {
    const until = async entry => {
      for (let n=0; n<800; n++) {
        if (existsSync(file(entry))) return;
        if (entry === 'ready' && child.exitCode !== null) break;
        await wait(10);
      }
      assert.fail(name + ' ' + entry + ' ' + stderr);
    };
    await until('ready');
    assert.ok(child.kill(signal));
    await wait(30);
    writeFileSync(file('release'), '');
    await until('done');
  }
  const [code, termination] = await exited;
  const log = readFileSync(file('log'), 'utf8').trim().split('\n').map(line => JSON.parse(line));
  if (signal) assert.deepEqual([code,termination],[null,signal],stderr);
  else {
    assert.equal(termination,null);
    assert.notEqual(code,0);
    assert.match(stderr,fail ? /Command failed/ : /SyntaxError/);
  }
  const steps = log.map(row => row[0]);
  const first = name.startsWith('root-html-') ? 'set' : 'open';
  const expected = ['list', first];
  if (name === 'image-ratio' && interrupt !== 'open' && fail !== 'open') {
    expected.push('open', 'set', 'snapshot');
  }
  if (interrupt === 'eval' || !signal && fail !== 'open') expected.push('eval');
  if (signal) expected.push('returned');
  if (name === 'image-ratio') t.diagnostic(JSON.stringify({ stage:interrupt || fail || 'parse', signal, steps, active:existsSync(file('active')) }));
  assert.deepEqual(steps, [...expected,'close','list'], name);
  const session = log[1][1];
  assert.match(session, /^spinon-[a-z-]+-[0-9a-f-]{36}$/);
  for (const [,id] of log.slice(1,-1)) assert.equal(id,session);
  assert.deepEqual(log.at(-1),['list']);
  assert.deepEqual(readdirSync(tmp),[]);
}

for (const [stage, settings] of [
  ['첫 열기 실패', { fail:'open' }],
  ['열기 도중 중단', { interrupt:'open', signal:'SIGTERM' }],
  ['화면 조회 도중 중단', { interrupt:'snapshot', signal:'SIGINT' }],
  ['좌표 측정 도중 중단', { interrupt:'eval', signal:'SIGHUP' }],
  ['좌표 해석 실패', {}],
]) {
  test('이미지 비율 검사에서 '+stage+' 후 전용 브라우저만 닫는다', t => exercise(t, 'image-ratio', settings));
}

for (const name of ["line-breaks","text-transform","page-scroll","scroll-boxes","absolute-boxes","root-html-color-filters","root-html-clip-path"]) {
  test(name+' 첫 명령에 늦게 응답해도 전용 세션을 닫는다', async t => {
    await exercise(t,name,{interrupt:name.startsWith('root-html-')?'set':'open',signal:'SIGTERM'});
  });
}
for (const signal of ['SIGINT','SIGHUP']) {
  test(signal+' 관찰 중 정리와 신호 전달', async t => {
    await exercise(t,'text-transform',{interrupt:'eval',signal});
  });
}
for (const fail of ['open','eval','close',undefined]) {
  test((fail || '응답 파싱')+' 실패를 숨기지 않고 정리한다', async t => {
    await exercise(t,'text-transform',{fail});
  });
}
