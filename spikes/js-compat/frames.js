(() => {
  const events = [];
  const times = [];
  globalThis.frameCheck = { events, times };
  try {
    requestAnimationFrame(null);
    throw Error('invalid-accepted');
  } catch (error) {
    if (!(error instanceof TypeError)) throw error;
    events.push('invalid');
  }
  const cleared = requestAnimationFrame(() => events.push('cleared'));
  cancelAnimationFrame(cleared);
  cancelAnimationFrame(cleared);
  requestAnimationFrame(function first(time) {
    if (this !== globalThis || arguments.length !== 1) throw Error('receiver');
    events.push('first');
    times.push(time);
    queueMicrotask(() => {
      events.push('micro');
      cancelAnimationFrame(later);
    });
    requestAnimationFrame(next => {
      events.push('next');
      times.push(next);
      frameCheck.done = true;
    });
    throw Error('frame-example');
  });
  const later = requestAnimationFrame(() => events.push('late'));
  requestAnimationFrame(time => {
    events.push('last');
    times.push(time);
  });
  events.push('sync');
})();
