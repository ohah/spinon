import {
  unstable_scheduleCallback as schedule, unstable_cancelCallback as cancel,
  unstable_NormalPriority as normal, unstable_UserBlockingPriority as input,
  unstable_shouldYield as shouldYield, unstable_now as now,
} from 'scheduler';

const trace = [];
globalThis.trace = trace;
globalThis.scheduleWork = () => {
  cancel(schedule(normal, () => trace.push('cancelled')));
  schedule(normal, () => {
    trace.push('normal');
    return () => trace.push('continuation');
  });
  schedule(input, () => trace.push('input'));
};
globalThis.delayWork = () => schedule(normal, () => trace.push('delayed'), { delay: 8 });
globalThis.earlierWork = () => schedule(normal, () => trace.push('earlier'), { delay: 3 });
globalThis.yieldWork = step => schedule(normal, () => {
  trace.push(now(), shouldYield());
  step(4);
  trace.push(now(), shouldYield());
  step(1);
  trace.push(now(), shouldYield());
});
