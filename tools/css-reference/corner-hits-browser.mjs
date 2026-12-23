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

/** 칸을 세로로 놓고 점마다 맨 위에 있는 요소가 자르는 상자이면 1, 그 자식이면 2로 적는다. */
function measureCells(samples) {
  document.body.style.margin = '0';
  document.body.innerHTML = samples.map(({ html }) => html).join('');
  return samples.map(({ points }, i) => points.map(([x, y]) =>
    ['section', 'article'].indexOf(document.elementFromPoint(x, 80 * i + y).localName) + 1).join(''));
}

export const measureClipHits = samples => run(measureCells, samples, 80 * samples.length + 100);

export const measureCornerHits = samples => run(measure, samples, 780);

function run(measure, samples, height) {
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser', ['--session', 'spinon-hits-' + process.pid + '-' + height, ...args],
    { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });
  try {
    call('open', 'about:blank');
    call('set', 'viewport', '360', String(height), '1');
    return JSON.parse(call('eval', '(' + measure + ')(' + JSON.stringify(samples) + ')'));
  } finally {
    call('close');
  }
}
