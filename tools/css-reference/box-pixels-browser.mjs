// 상자 하나가 칠하는 픽셀의 색을 Chrome의 화면에서 읽는다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { decodeRgbaPng } from './read-png-rgba.mjs';

const columns = 40;
let opened = 0;

/** 이어지는 같은 값을 `[개수, 값, …]`으로 줄인다. */
const shorten = values => values.reduce((list, value) => {
  if (list.length && list.at(-1) === value) list[list.length - 2] += 1;
  else list.push(1, value);
  return list;
}, []);

/** `scale`배인 화면에서 테두리의 너비(CSS px)마다 배치에 쓰는 픽셀 수를 잰다. */
export function measureBorderWidths(widths, scale) {
  const session = 'spinon-widths-' + process.pid + '-' + String(scale).replace('.', '-');
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, '--args', '--force-device-scale-factor=' + scale, ...args], { encoding: 'utf8', timeout: 60_000 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-widths-'));
  const path = join(temp, 'scene.html');
  try {
    writeFileSync(path, '<!doctype html><meta charset="utf-8">'
      + widths.map(width => '<p style="width:0;border-left:' + width + ' solid"></p>').join(''));
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', '360', '780', String(scale));
    assert.equal(JSON.parse(call('eval', 'devicePixelRatio')), scale);
    const measured = JSON.parse(call('eval', '[...document.querySelectorAll("p")].map(p=>p.getBoundingClientRect().width)'));
    return measured.map(width => {
      const pixels = Math.round(width * scale);
      assert.ok(Math.abs(width * scale - pixels) < 0.02, String(width));
      return pixels;
    });
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

/**
 * 배율이 2.625인 화면에서 상자마다 배경이 덮는 픽셀의 `[왼쪽, 위, 오른쪽, 아래]` 끝을 잰다. 상자는
 * `[x, y, 너비, 높이]`이고 단위는 CSS px이다. 칸의 크기는 정수 개의 픽셀이다.
 */
export function measureBoxEdges(boxes) {
  const session = 'spinon-edges-' + process.pid;
  // 개발자 도구로 배율을 흉내 내면 CSS 픽셀에 맞춘 상자를 확대한다. 기기처럼 처음부터 배율을 정해 띄운다.
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, '--args', '--force-device-scale-factor=2.625', ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-edges-'));
  const [path, shot] = ['scene.html', 'shot.png'].map(name => join(temp, name));
  const [scale, cell, count] = [2.625, 40, 12];
  const size = [count * cell, Math.ceil(boxes.length / count) * cell];
  try {
    writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>body{margin:0;background:#fff}div{position:absolute;background:#000}</style>'
      + boxes.map(([x, y, width, height], i) => '<div style="left:' + (i % count * cell + x) + 'px;top:'
        + (Math.floor(i / count) * cell + y) + 'px;width:' + width + 'px;height:' + height + 'px"></div>').join(''));
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', ...size.map(String), String(scale));
    assert.deepEqual(JSON.parse(call('eval', '[innerWidth,innerHeight,devicePixelRatio]')), [...size, scale]);
    call('screenshot', shot);
    const image = decodeRgbaPng(readFileSync(shot));
    const pixels = cell * scale;
    return boxes.map((_, i) => {
      const [left, top] = [i % count * pixels, Math.floor(i / count) * pixels];
      const dark = (x, y) => image.getPixel(left + x, top + y)[0] === 0;
      const covered = Array.from({ length: pixels }, (_, n) => n);
      const columns = covered.filter(x => covered.some(y => dark(x, y)));
      const rows = covered.filter(y => covered.some(x => dark(x, y)));
      return [columns[0], rows[0], columns.at(-1) + 1, rows.at(-1) + 1];
    });
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

/**
 * 흰 바탕에 요소를 칸마다 하나씩 놓고 픽셀의 색을 읽는다. 요소는 칸의 왼쪽 위에 놓는다.
 * 결과는 `[[줄 수, [개수, 색, …]], …]`이고 색은 `rrggbb`이다. `style`은 요소에 적용할 스타일시트다.
 */
export function measureBoxPixels(cards, [width, height], style = '') {
  // 닫는 중인 브라우저에 다음 화면을 열지 않도록 부를 때마다 새 이름을 쓴다.
  const session = 'spinon-boxes-' + process.pid + '-' + ++opened;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 4 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-boxes-'));
  const [path, shot] = ['scene.html', 'shot.png'].map(name => join(temp, name));
  const size = [columns * width, Math.ceil(cards.length / columns) * height];
  const place = i => [i % columns * width, Math.floor(i / columns) * height];
  try {
    writeFileSync(path, '<!doctype html><meta charset="utf-8"><style>body{margin:0;background:#fff}'
      + '.cell{position:absolute;width:' + width + 'px;height:' + height + 'px;overflow:hidden}' + style + '</style>'
      + cards.map((html, i) => {
        const [left, top] = place(i);
        return '<div class="cell" style="left:' + left + 'px;top:' + top + 'px">' + html + '</div>';
      }).join(''));
    call('open', pathToFileURL(path).href);
    call('set', 'viewport', ...size.map(String), '1');
    const evaluate = expression => JSON.parse(call('eval', expression));
    evaluate('Promise.all([...document.fonts].map(font=>font.load())).then(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done(1)))))');
    const agent = evaluate('navigator.userAgent');
    assert.match(agent, /Chrome\/159\./);
    assert.deepEqual(evaluate('[innerWidth,innerHeight,devicePixelRatio]'), [...size, 1]);
    call('screenshot', shot);
    const image = decodeRgbaPng(readFileSync(shot));
    assert.deepEqual([image.width, image.height], size);
    const color = (x, y) => [...image.getPixel(x, y)].slice(0, 3).map(value => value.toString(16).padStart(2, '0')).join('');
    const results = cards.map((_, i) => {
      const [left, top] = place(i);
      const rows = Array.from({ length: height }, (_, y) =>
        shorten(Array.from({ length: width }, (_, x) => color(left + x, top + y))));
      const same = shorten(rows.map(row => JSON.stringify(row)));
      return Array.from({ length: same.length / 2 }, (_, n) => [same[2 * n], JSON.parse(same[2 * n + 1])]);
    });
    return { agent, results };
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}
