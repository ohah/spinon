(() => {
  const observed = globalThis.diagnostics = { converted: 0, calls: [], rejections: [] };
  if (typeof addEventListener === 'function') {
    addEventListener('unhandledrejection', event => {
      event.preventDefault();
      observed.rejections.push(event.reason);
    });
  }
  const opaque = { toString() { ++observed.converted; throw Error('unexpected-coercion'); } };
  for (const name of ['debug', 'log', 'info', 'warn', 'error']) {
    if (console[name](opaque, 'console-payload') !== undefined) throw Error(name);
    observed.calls.push(name);
  }
  Promise.reject('caught').catch(() => {});
  const deferred = Promise.reject('deferred');
  queueMicrotask(() => deferred.catch(() => {}));
  Promise.reject('unhandled-a');
  Promise.resolve().then(() => { throw 'unhandled-b'; });
  Promise.reject('forwarded').then().catch(() => {});
})();
