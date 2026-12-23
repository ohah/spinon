// 둥근 상자가 점을 받는지 Chrome의 elementFromPoint로 확인한다.
import { execFileSync } from 'node:child_process';

function measure(samples) {
  document.body.style.margin = '0';
  return samples.map(({ box: [x, y, width, height], radius, points }) => {
    const element = document.createElement('div');
    element.style.cssText = 'position:absolute;left:' + x + 'px;top:' + y + 'px;width:' + width + 'px;height:' + height + 'px;border-radius:' + radius;
    document.body.append(element);
    const hits = points.map(point => Number(document.elementFromPoint(...point) === element));
    element.remove();
    return hits.join('');
  });
}

export function measureCornerHits(samples) {
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', 'spinon-hits-' + process.pid, ...args],
    { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });
  try {
    call('open', 'about:blank');
    return JSON.parse(call('eval', '(' + measure + ')(' + JSON.stringify(samples) + ')'));
  } finally {
    call('close');
  }
}
