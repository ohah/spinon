// 모의 큐는 경로 선택과 가상 시각 검증만 담당한다.
globalThis.installQueue = mode => {
  const pending = [];
  const calls = [];
  let time = 0;
  let id = 0;
  function post(api, run, delay = 0) {
    calls.push([api, delay]);
    pending.push({ id: ++id, run, at: time + delay });
    return id;
  }
  function drain() {
    let count = 0;
    while (pending.length) {
      if (++count > 100) throw new Error('작업 큐 상한 초과');
      pending.sort((a, b) => a.at - b.at || a.id - b.id);
      const task = pending.shift();
      time = Math.max(time, task.at);
      task.run();
    }
  }
  if (mode !== 'bare') {
    globalThis.setTimeout = (run, delay) => post('timer', run, delay);
    globalThis.clearTimeout = handle => {
      calls.push(['clear', handle]);
      const index = pending.findIndex(task => task.id === handle);
      if (index >= 0) pending.splice(index, 1);
    };
    if (mode === 'date') Date.now = () => 100 + time;
    else globalThis.performance = { now: () => time };
  }
  if (mode === 'channelOnly') delete globalThis.setTimeout;
  if (mode === 'noClear') delete globalThis.clearTimeout;
  if (['channel', 'channelOnly', 'immediate'].includes(mode)) {
    globalThis.MessageChannel = class {
      port1 = {};
      port2 = { postMessage: () => post('message', () => this.port1.onmessage()) };
    };
  }
  if (mode === 'immediate') globalThis.setImmediate = run => post('immediate', run);
  return { calls, drain, step: amount => { time += amount; } };
};
