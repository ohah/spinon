import {
  unstable_scheduleCallback as schedule, unstable_cancelCallback as cancel,
  unstable_NormalPriority as normal, unstable_UserBlockingPriority as input,
  unstable_shouldYield as shouldYield, unstable_now as now,
} from 'scheduler';

const trace = [];
const dateNow = Date.now;
let movedBack;
try {
  Date.now = () => 1000;
  const first = now();
  Date.now = () => 0;
  movedBack = now() < first;
} finally {
  Date.now = dateNow;
}

globalThis.liveScheduler = {
  movedBack, trace,
  start() {
    cancel(schedule(normal, () => trace.push('cancelled')));
    schedule(normal, () => {
      trace.push('normal');
      const first = now();
      while (now() - first < 6) { /* 스케줄러의 기본 양보 시점을 넘긴다. */ }
      trace.push(shouldYield() ? 'yield' : 'no-yield');
      queueMicrotask(() => trace.push('micro'));
      return () => {
        trace.push('continued');
        schedule(normal, () => trace.push('delayed'), { delay: 4 });
      };
    });
    schedule(input, () => trace.push('input'));
  },
};
