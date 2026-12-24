// 글자나 선이 덮는 픽셀을 Chrome의 화면에서 읽는다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { atScale } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

/** 조건 하나가 화면에서 차지하는 칸. 넘친 글자가 옆 칸에 닿지 않게 넉넉히 둔다. */
const cells = {
  whole: { width: 740, height: 620, left: 320, top: 40 },
  // 배율이 2.625여도 정수 개의 픽셀이다.
  scaled: { width: 744, height: 624, left: 320, top: 40 },
};
/** 선과 글자는 상자보다 바깥에 놓일 수 있다. */
const margin = 16;

/** 굵기 축이 있는 글꼴만 굵기의 범위를 적는다. 나머지는 Chrome이 획을 넓혀 굵게 그린다. */
const fontFace = (family, path, weight = '400') => '@font-face{font-family:"' + family + '";font-weight:' + weight
  + ';src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/' + path).toString('base64') + ')}';

/** 조건을 칸마다 하나씩 놓고, 글자와 카드가 칸에서 차지하는 범위를 돌려준다. */
function place(cards, cell, columns) {
  document.body.replaceChildren();
  for (const [i, [style, html]] of cards.entries()) {
    const card = document.createElement('div');
    card.className = 'card';
    card.style.cssText = style;
    card.innerHTML = html;
    const wrapper = document.createElement('div');
    wrapper.style.cssText = 'position:absolute;left:' + (i % columns * cell.width + cell.left) + 'px;top:'
      + (Math.floor(i / columns) * cell.height + cell.top) + 'px';
    wrapper.append(card);
    document.body.append(wrapper);
  }
  return Promise.all(['Roboto', 'Ahem', 'Noto Sans KR'].map(name => document.fonts.load('16px "' + name + '"', 'g한')))
    .then(() => document.fonts.ready).then(() => [...document.querySelectorAll('.card')].map((card, i) => {
      const range = document.createRange();
      range.selectNodeContents(card);
      const rects = [...range.getClientRects(), card.getBoundingClientRect()];
      const [x, y] = [i % columns * cell.width, Math.floor(i / columns) * cell.height];
      const edges = (key, origin) => rects.map(rect => rect[key] - origin);
      return [Math.min(...edges('left', x)), Math.min(...edges('top', y)),
        Math.max(...edges('right', x)), Math.max(...edges('bottom', y))].map(Math.round);
    }));
}

/**
 * 한 칸에서 어두운 픽셀이 이어지는 구간을 줄마다 모은다. 양 끝은 픽셀을 덮은 비율로 소수점까지 구한다.
 * Chrome은 사각형의 모서리와 맞닿은 픽셀에 10%보다 옅은 얼룩을 남긴다. 이런 픽셀은 읽지 않는다.
 * macOS는 글자의 가장자리를 번지게 그린다. 48픽셀보다 큰 글자는 윗변을 0.56픽셀까지 위로 넓힌다. `solid`에 0보다
 * 큰 비율을 넣으면 그보다 많이 덮은 픽셀만 온전한 픽셀로 센다.
 */
function readRows(image, left, top, [fromX, fromY, toX, toY], origin, solid) {
  const rows = [];
  for (let y = fromY; y < toY; ++y) {
    const spans = [];
    let previous = 0;
    for (let x = fromX; x < toX; ++x) {
      const dark = 1 - image.getPixel(left + x, top + y)[0] / 255;
      const cover = solid ? Number(dark >= solid) : dark < 0.1 ? 0 : dark;
      if (cover > 0 && previous === 0) spans.push([x + 1 - cover, x + 1]);
      else if (cover > 0) spans.at(-1)[1] = x + cover;
      previous = cover;
    }
    if (!spans.length) continue;
    const row = spans.flat().map(x => Math.round((x - origin[0]) * 100) / 100);
    const last = rows.at(-1);
    if (last && last[0] + last[1] === y - origin[1] && last.slice(2).join() === row.join()) last[1] += 1;
    else rows.push([y - origin[1], 1, ...row]);
  }
  return rows;
}

/**
 * 카드의 스타일과 내용마다 검은 픽셀이 덮는 `[y, 높이, 왼쪽, 오른쪽, …]`을 잰다. 좌표는 카드의 왼쪽 위에서 잰다.
 * `layers`는 차례로 적용할 스타일시트다. 조건마다 스타일시트 수만큼 결과가 나온다. `scale`은 화면의 배율이다.
 */
export function measurePixelRows(cards, layers, { solid = 0, scale = 1 } = {}) {
  const cell = scale === 1 ? cells.whole : cells.scaled;
  const page = scale === 1 ? { columns: 4, rows: 10 } : { columns: 2, rows: 2 };
  const origin = [cell.left, cell.top].map(at => at * scale);
  const session = 'spinon-pixels-' + process.pid + '-' + String(scale).replace('.', '-');
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, ...atScale(scale), ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-pixels-'));
  const path = join(temp, 'scene.html');
  const shot = join(temp, 'shot.png');
  const size = [page.columns * cell.width, page.rows * cell.height];
  const results = [];
  try {
    writeFileSync(path, '<!doctype html><html lang="en"><meta charset="utf-8"><style>'
      + fontFace('Roboto', 'Roboto-Variable.ttf', '100 900') + fontFace('Ahem', 'Ahem.ttf')
      + fontFace('Noto Sans KR', 'c15-3/NotoSansKR-VF.ttf', '100 900')
      + 'body{margin:0;background:#fff}</style><style id="layer"></style><body>');
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', ...size.map(String), String(scale));
    const evaluate = expression => JSON.parse(call('eval', expression));
    const agent = evaluate('navigator.userAgent');
    assert.match(agent, /Chrome\/159\./);
    assert.deepEqual(evaluate('[innerWidth,innerHeight,devicePixelRatio]'), [...size, scale]);
    const count = page.columns * page.rows;
    for (let i = 0; i < cards.length; i += count) {
      const chunk = cards.slice(i, i + count);
      const areas = evaluate('(' + place + ')(' + [chunk, cell, page.columns].map(value => JSON.stringify(value)).join() + ')')
        .map(([left, top, right, bottom]) => [left - margin, top - margin, right + margin, bottom + margin]);
      for (const [index, [left, top, right, bottom]] of areas.entries()) {
        assert.ok(left >= 0 && top >= 0 && right <= cell.width && bottom <= cell.height, '칸을 넘은 조건: ' + (i + index));
      }
      const images = layers.map(rules => {
        evaluate('new Promise(done=>{document.getElementById("layer").textContent=' + JSON.stringify(rules)
          + ';requestAnimationFrame(()=>requestAnimationFrame(()=>done(1)))})');
        call('screenshot', shot);
        return decodeRgbaPng(readFileSync(shot));
      });
      for (const index of chunk.keys()) {
        const [left, top] = [index % page.columns * cell.width, Math.floor(index / page.columns) * cell.height].map(at => at * scale);
        const area = areas[index].map(at => Math.round(at * scale));
        results.push(images.map(image => readRows(image, left, top, area, origin, solid)));
      }
    }
    return { agent, results };
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}
