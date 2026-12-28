export const version = 'A';
let message = version;
export function label(count) {
  return message + ' ' + count;
}
if (import.meta.hot) {
  const data = import.meta.hot.data;
  message = (data.closed || '') + version;
  globalThis.showLabel = value => { message += value; };
  import.meta.hot.dispose(saved => {
    saved.closed = version + '→';
    delete globalThis.showLabel;
  });
  import.meta.hot.accept(next => {
    if (next.version === 'D') throw new Error('전체 리로드 검사');
    globalThis.showLabel(' ' + version + ' 수락');
  });
}
