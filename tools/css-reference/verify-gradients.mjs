// 그러데이션 배경이 칠하는 픽셀을 Chrome에서 읽어 기준과 비교한다. 폴더를 주면 그곳에 저장하고, 씨앗을 주면 다른 카드를 읽는다.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { measureBoxPixels } from './box-pixels-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';
import { cardStyle, cell, gradientCards, gradientInlines, gradientPages, gradientUses, pageCell, scale } from './gradient-samples.mjs';
import { measurePages } from './page-pixels-browser.mjs';

const font = '@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64') + ')}';
const [capture, seed] = process.argv.slice(2);
const seeds = seed ? { seed: Number(seed) } : {};
const [shapes, places] = gradientCards(seeds);
const inlines = gradientInlines(seeds);
const pages = gradientPages(seeds);

/** 기준이 커지지 않게 몇 행과 몇 열마다 한 픽셀만 남긴다. 행마다 시작하는 열을 옮겨 모든 열을 고르게 담는다. */
function sampled(pixels, step) {
  const spread = row => Array.from({ length: row.length / 2 }, (_, i) => Array(row[2 * i]).fill(row[2 * i + 1])).flat();
  const rows = pixels.flatMap(([count, row]) => Array(count).fill(row)).filter((_, y) => y % step === 0);
  return rows.map((row, i) => spread(row).filter((_, x) => x % step === i % step).reduce((list, color) => {
    if (list.length && list.at(-1) === color) list[list.length - 2] += 1;
    else list.push(1, color);
    return list;
  }, []));
}

function check(name, size, at, cases) {
  // 씨앗을 주고 잴 때는 픽셀을 빼지 않는다.
  const step = seed ? 1 : at === 1 ? 3 : 5;
  const text = '{"agent":"Chrome/159","cell":' + JSON.stringify(size) + ',"scale":' + at + ',"step":' + step + ',"style":' + JSON.stringify(cardStyle) + ',"cases":[\n'
    + cases.map(({ pixels, ...item }) => '  ' + JSON.stringify({ ...item, pixels: sampled(pixels, step) })).join(',\n') + '\n]}\n';
  const file = name + (at === 1 ? '' : '-' + at) + '.json';
  if (capture) writeFileSync(join(capture, file), text);
  else assert.ok(text === read('tests/fixtures/css/references/' + file).toString(), file);
  console.log('Chrome 159 ·', file, cases.length, '가지');
}

for (const at of [1, scale]) {
  for (const [name, all] of [['gradient-shapes', shapes], ['gradient-places', places], ['gradient-inlines', inlines], ['gradient-uses', gradientUses]]) {
    const cards = at === 1 || all === gradientUses ? all : all.slice(0, 60);
    const { agent, results } = measureBoxPixels(cards, cell, font + cardStyle, at);
    assert.match(agent, /Chrome\/159/);
    check(name, cell, at, cards.map((html, i) => ({ html, pixels: results[i] })));
  }
  const states = measurePages(at === 1 ? pages : pages.slice(0, 40), { style: font + cardStyle, cell: pageCell, at });
  check('gradient-pages', pageCell, at, states.map(({ at: scroll, pixels }, i) => ({ ...pages[i], scroll, pixels })));
}
