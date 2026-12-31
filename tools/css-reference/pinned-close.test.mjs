// 과거 화면과 사용자 브라우저에 영향을 주지 않도록 도구와 실행 폴더를 격리한다.
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';

import { devTools } from './pinned-session.mjs';

const names = ['c13-2-scroll', 'c13-3-scroll-gesture', 'c13-3-style-invalidation',
  'c18-2-alpha', 'c18-3-object-fit', 'c19-2-mobile'];
const driver = `#!/usr/bin/env node
const fs = require('node:fs');
const file = key => require('node:path').join(__dirname, key);
const { port, delay, failure, replay } = JSON.parse(fs.readFileSync(file('config')));
const args = process.argv.slice(2);
const log = (...row) => fs.appendFileSync(file('log'), JSON.stringify(row)+'\\n');
const active = () => fs.existsSync(file('active')) ? [fs.readFileSync(file('active'), 'utf8')] : [];
if (args[0] === '--version') console.log(replay?.browser.captureTool.version ?? '대역');
else if (args.join(' ') === 'session list --json') {
  log('list', ...active());
  console.log(JSON.stringify({success:true, data:{sessions:['existing', ...active()]}}));
} else {
  const [flag, name, command] = args;
  if (flag !== '--session') throw Error('세션 누락');
  log(command, name);
  if (command === delay) {
    fs.writeFileSync(file('ready'), '');
    const until = Date.now()+8000;
    while (!fs.existsSync(file('release')) && Date.now()<until)
      Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 10);
    log('returned', name);
  }
  if (command === 'set') fs.writeFileSync(file('active'), name);
  if (command === 'get') console.log('ws://127.0.0.1:'+port+'/devtools/browser/test');
  if (replay && command === 'eval') {
    if (args[3] !== 'JSON.stringify(window.read_c18_2_oracle())') throw Error('관찰식 불일치');
    const {width,height,deviceScaleFactor:dpr} = replay.viewport;
    console.log(JSON.stringify(JSON.stringify({
      viewport:{width,height,dpr}, image:replay.image, browser:replay.browser.userAgent,
    })));
  }
  if (replay && command === 'screenshot') {
    fs.copyFileSync(file('source.png'), args[3]);
    console.log('저장됨');
  }
  if (command === 'close' && active()[0] === name) fs.unlinkSync(file('active'));
  if (command === failure) process.exit(3);
}
`;

async function run(t, name, { delay, failure, signal, replay, version = '159.0.0.0', revision = 'unknown' } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'spinon-pinned-'));
  const file = key => join(dir, key);
  t.after(() => rmSync(dir, { recursive:true, force:true }));
  const script = 'tools/css-reference/capture-'+name+'-precomparison.mjs';
  for (const path of [script, 'tools/css-reference/read-png-rgba.mjs', 'tools/css-reference/pinned-session.mjs',
    'packages/cli/scripts/browser-session.mjs', 'packages/cli/scripts/dev-interrupt.mjs']) {
    mkdirSync(dirname(file(path)), { recursive:true });
    const source = new URL('../../'+path, import.meta.url);
    copyFileSync(source, file(path));
  }
  const observation = 'spec/internal/evidence/c18-2-alpha-precomparison-2026-10-16/chrome155-observation.json';
  if (replay) {
    const origin = new URL('../../'+observation, import.meta.url);
    replay = JSON.parse(readFileSync(origin,'utf8'));
    version = replay.browser.product.slice('Chrome/'.length);
    revision = replay.browser.revision;
    copyFileSync(new URL(replay.screenshot.path,origin), file('source.png'));
    for (const path of [replay.fixture.path,replay.fixture.imagePath]) {
      mkdirSync(dirname(file(path)), {recursive:true});
      copyFileSync(new URL('../../'+path,import.meta.url),file(path));
    }
  }
  const server = createServer((req, res) => {
    assert.equal(req.url, '/json/version');
    if (delay === 'version') return writeFileSync(file('ready'), '');
    res.end(JSON.stringify({Browser:'Chrome/'+version, 'WebKit-Version':revision}));
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  t.after(() => { server.close(); server.closeAllConnections(); });
  const agent = file('agent-browser');
  writeFileSync(agent, driver, {mode:0o700});
  writeFileSync(file('config'), JSON.stringify({port:server.address().port, delay, failure, replay}));
  const child = spawn(process.execPath, [script], {cwd:dir, env:{
    ...process.env, PATH:dir+':'+process.env.PATH, AGENT_BROWSER_BIN:agent,
  }, stdio:['ignore','ignore','pipe'], timeout:15000, killSignal:'SIGKILL'});
  const exited = once(child, 'close');
  let error = '';
  child.stderr.setEncoding('utf8').on('data', text => { error += text; });
  try {
    if (signal) {
      for (let n=0; n<800 && !existsSync(file('ready')) && child.exitCode === null; n++) await wait(10);
      assert.ok(existsSync(file('ready')), error);
      assert.ok(child.kill(signal));
      await wait(30);
      writeFileSync(file('release'), '');
    }
    const [code, termination] = await exited;
    if (signal) assert.deepEqual([code,termination], [null,signal], error);
    else if (replay) {
      assert.deepEqual([code,termination], [0,null], error);
      replay.browser.platform = process.platform;
      assert.deepEqual(JSON.parse(readFileSync(file(observation),'utf8')),replay);
    } else {
      assert.equal(termination,null);
      assert.notEqual(code,0);
      assert.match(error, failure ? /Command failed/ : /Chrome 155/);
    }
    const log = readFileSync(file('log'),'utf8').trim().split('\n').map(line => JSON.parse(line));
    const expected = ['list','set'];
    if (delay === 'set') expected.push('returned');
    else if (failure !== 'set') expected.push('get');
    if (replay) expected.push('open','wait','eval','screenshot');
    if (failure === 'open') expected.push('open');
    assert.deepEqual(log.map(row=>row[0]), [...expected,'close','list']);
    assert.match(log[1][1], /^spinon-[a-z0-9-]+-[0-9a-f-]{36}$/);
    assert.ok(log[1][1].length <= 56, '소켓 경로를 위해 짧은 세션 이름을 유지한다');
    for (const [,id] of log.slice(1,-1)) assert.equal(id,log[1][1]);
    assert.deepEqual(log.at(-1), ['list']);
    assert.ok(!existsSync(file('active')));
  } finally {
    writeFileSync(file('release'), '');
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
    await exited;
  }
}

for (const [index,name] of names.entries()) {
  test(name+' 첫 설정 도중 중단해도 전용 세션을 닫는다',
    t => run(t,name,{delay:'set',signal:['SIGTERM','SIGINT','SIGHUP'][index%3]}));
  test(name+' 다른 버전에서 화면을 저장하지 않는다', t => run(t,name));
  test(name+' 기준 버전에서 열기에 실패해도 닫는다', t => run(t,name,{
    version:name.startsWith('c13-') ? '155.0.8059.40' : '155.1.2.3',
    revision:'537.36 (@cfaadc5a132d78e1828635aa8405a499f3e14864)', failure:'open',
  }));
}
test('보관한 알파 화면과 대역 응답으로 임시 폴더의 출력과 정상 종료를 대조한다',
  t => run(t,'c18-2-alpha',{replay:true}));
test('C13은 리비전이 달라도 거부한다', t => run(t,names[0],{version:'155.0.8059.40'}));
test('버전 응답을 기다리다 중단하면 연결과 세션을 정리한다',
  t => run(t,names[1],{delay:'version',signal:'SIGINT'}));
test('첫 설정에 실패해도 종료를 확인한다', t => run(t,names[2],{failure:'set'}));
test('종료 오류를 버전 오류와 함께 전달한다', t => run(t,names[3],{failure:'close'}));

class Socket extends EventTarget {
  sent = [];
  closed = 0;
  send(text) { this.sent.push(JSON.parse(text)); }
  close() { this.closed++; }
  reply(data) { this.dispatchEvent(new MessageEvent('message', {data:JSON.stringify(data)})); }
}

test('개발자 도구의 응답 순서와 개별 오류를 구별한다', async () => {
  const socket = new Socket();
  const connection = devTools(socket, new AbortController().signal);
  const opening = connection.open();
  socket.dispatchEvent(new Event('open'));
  const send = await opening;
  const first = send('Runtime.enable');
  const second = send('Runtime.evaluate', { expression:'1' });
  assert.deepEqual(socket.sent, [
    {id:1,method:'Runtime.enable',params:{}},
    {id:2,method:'Runtime.evaluate',params:{expression:'1'}},
  ]);
  socket.reply({method:'Runtime.executionContextCreated'});
  socket.reply({id:2,result:{value:1}});
  socket.reply({id:1,error:{message:'거부'}});
  await assert.rejects(first,/Runtime.enable: 거부/);
  assert.deepEqual(await second,{value:1});
  const empty = send('Page.enable');
  socket.reply({id:3});
  assert.deepEqual(await empty,{});
  connection.close();
  assert.equal(socket.closed,1);
});

for (const state of ['연결 중','응답 대기','연결 끊김','잘못된 응답']) {
  test('개발자 도구 '+state+' 경로에서 남은 대기를 정리한다', async () => {
    const socket = new Socket();
    const controller = new AbortController();
    const connection = devTools(socket, controller.signal);
    const opening = connection.open();
    if (state === '연결 중') {
      controller.abort(new Error('중단'));
      await assert.rejects(opening,/중단/);
    } else {
      socket.dispatchEvent(new Event('open'));
      const send = await opening;
      const waiting = [send('Runtime.evaluate'),send('Page.enable')];
      if (state === '응답 대기') controller.abort(new Error('중단'));
      if (state === '연결 끊김') socket.dispatchEvent(new Event('close'));
      if (state === '잘못된 응답') socket.dispatchEvent(new MessageEvent('message',{data:'{'}));
      for (const request of [...waiting,send('Page.enable')]) {
        await assert.rejects(request, state === '잘못된 응답' ? SyntaxError : /중단|연결 종료/);
      }
      assert.equal(socket.sent.length,2);
    }
    connection.close();
    assert.equal(socket.closed,1);
  });
}
