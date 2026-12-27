// 이 파일은 새 Context의 첫 평가다. 아직 타이머를 설치하지 않았다.
globalThis.order = ['sync'];
Promise.resolve().then(() => order.push('reaction')).then(() => order.push('chained'));
order.push('end');
const bytes = new Uint8Array(new ArrayBuffer(4));
new DataView(bytes.buffer).setUint32(0, 0x1234abcd, false);
const keys = new Map([[1, 'before'], [NaN, 'second'], [1, 'after']]);
const date = new Date(Date.UTC(2025, 0, 2, 3, 4, 5, 6));
globalThis.engine = {
  map: [...keys.values()],
  set: [...new Set(['a', 'b', 'a'])],
  bytes: [...bytes],
  utc: date.toISOString(),
  sameGlobal: this === globalThis,
  locale: date.toLocaleDateString('ko-KR', { timeZone: 'UTC' }),
  types: Object.fromEntries([
    'Intl', 'WebAssembly', 'Temporal', 'document', 'window', 'console', 'console.log',
    'setImmediate', 'setTimeout', 'clearTimeout', 'MessageChannel', 'MessagePort',
    'performance', 'queueMicrotask', 'requestAnimationFrame', 'AbortController',
    'URL', 'TextEncoder', 'fetch', 'process', 'Worker',
  ].map(name => [name, typeof name.split('.').reduce((value, key) => value?.[key], globalThis)])),
};
