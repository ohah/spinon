// Chrome과 스피논에서 같은 입력을 사용한다.
globalThis.events = ['sync'];
const cancelled = setTimeout(() => events.push('cancelled'), 0);
clearInterval(cancelled);
const removed = setInterval(() => events.push('removed'), 1);
clearTimeout(removed);
clearTimeout(removed);
Promise.resolve().then(() => events.push('promise'));
queueMicrotask(() => {
  events.push('microtask');
  Promise.resolve().then(() => events.push('chained'));
});
setTimeout(function (key, value) {
  events.push([this === globalThis, key, value]);
  queueMicrotask(() => events.push('nested'));
}, 0, 'arg', 7);
setTimeout(() => {
  events.push('next');
  let count = 0;
  const interval = setInterval(() => {
    events.push(++count);
    if (count === 2) {
      clearTimeout(interval);
      setTimeout(() => events.push('end'), 10);
    }
  }, 2);
}, 0);
events.push('after');
