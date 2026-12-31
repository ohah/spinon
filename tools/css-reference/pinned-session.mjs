// 화면이나 관찰 파일을 쓰기 전에 과거 수집 조건을 확인한다.
import assert from 'node:assert/strict';
import { browserSession } from '../../packages/cli/scripts/browser-session.mjs';

export function pinnedSession(prefix, viewport, { exactBuild }, capture) {
  return browserSession('spinon-' + prefix,
    () => ['set', 'viewport', String(viewport.width), String(viewport.height)],
    async (command, { name, signal, version }) => {
      const call = async (...args) => (await command(...args)).trim();
      const url = new URL(await call('get', 'cdp-url'));
      assert.ok(url.port && ['127.0.0.1','localhost','[::1]'].includes(url.hostname),
        '로컬 개발자 도구의 주소와 포트가 필요합니다');
      const read = async path => {
        const response = await fetch('http://' + url.host + '/json/' + path, {
          signal:AbortSignal.any([signal, AbortSignal.timeout(10000)]), redirect:'error',
        });
        assert.ok(response.ok, '개발자 도구 조회 실패');
        return response.json();
      };
      const browser = await read('version');
      const reason = 'Chrome 155 기준과 다른 브라우저입니다. ' + browser.Browser;
      if (exactBuild) {
        assert.equal(browser.Browser, 'Chrome/155.0.8059.40', reason);
        assert.match(browser['WebKit-Version'], /cfaadc5a132d78e1828635aa8405a499f3e14864/, reason);
      } else {
        assert.match(browser.Browser, /^Chrome\/155\./, reason);
      }
      const toolVersion = (await version()).trim();
      signal.throwIfAborted();
      const evaluate = async source => JSON.parse(JSON.parse(await call('eval', source)));
      let connection;
      const connect = async matches => {
        const targets = await read('list');
        const page = targets.find(t => t.type === 'page' && matches(t.url));
        assert.ok(page, '비교 페이지를 찾을 수 없습니다');
        signal.throwIfAborted();
        const endpoint = new URL(page.webSocketDebuggerUrl);
        assert.ok(endpoint.protocol === 'ws:' && endpoint.host === url.host);
        connection = devTools(new WebSocket(endpoint), signal);
        return connection.open();
      };
      try {
        return await capture({ call, evaluate, browser, name, toolVersion, connect });
      } finally {
        connection?.close();
      }
    });
}

// 연결 수립과 각 요청에 기한을 둔다. 응답이 오지 않아도 중단 신호가 모든 대기를 끝낸다.
export function devTools(socket, signal) {
  const pending = new Map();
  let next = 0;
  let stopped;
  function close(error = new Error('개발자 도구 연결 종료')) {
    if (stopped) return;
    stopped = error;
    signal.removeEventListener('abort', interrupt);
    for (const waiter of pending.values()) waiter.reject(error);
    pending.clear();
    socket.close();
  }
  const interrupt = () => close(signal.reason);
  signal.addEventListener('abort', interrupt, { once:true });
  socket.addEventListener('close', () => close());
  socket.addEventListener('error', () => close(new Error('개발자 도구 연결 실패')));
  socket.addEventListener('open', () => pending.get(0)?.resolve());
  socket.addEventListener('message', event => {
    try {
      const { id, error, result } = JSON.parse(event.data);
      if (!id || !pending.has(id)) return;
      const waiter = pending.get(id);
      if (error) waiter.reject(new Error(waiter.method + ': ' + error.message));
      else waiter.resolve(result ?? {});
    } catch (error) { close(error); }
  });
  async function request(id, method, params) {
    if (signal.aborted) interrupt();
    if (stopped) throw stopped;
    const timer = setTimeout(() => close(new Error(method + ' 응답 시간 초과')), 30000);
    try {
      return await new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject, method });
        if (id) socket.send(JSON.stringify({ id, method, params }));
      });
    } finally {
      clearTimeout(timer);
      pending.delete(id);
    }
  }
  return {
    async open() {
      await request(0, '연결');
      return (method, params = {}) => request(++next, method, params);
    },
    close:() => close(),
  };
}
