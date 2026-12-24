// 색 하나를 칠한 픽셀을 Chrome의 화면에서 읽는다. 화면의 색 공간은 sRGB로 고정한다.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { read } from './flex-grid-width-checks.mjs';
import { decodeRgbaPng } from './read-png-rgba.mjs';

/** 상자 하나의 크기와, 칠하는 방법마다 색을 읽는 자리 */
const cell = 24;
const uses = {
  background: { style: color => 'background-color:' + color, at: [12, 12] },
  text: { style: color => 'color:' + color, at: [12, 12] },
  border: { style: color => 'border-left:12px solid ' + color, at: [6, 12] },
  underline: { style: color => 'color:transparent;text-decoration:underline 6px ' + color, at: [12, 23] },
};
export const useNames = Object.keys(uses);

/** 브라우저를 열어 HTML을 차례로 그리고 닫는다. */
export function withBrowser(name, use) {
  const session = 'spinon-' + name + '-' + process.pid;
  const call = (...args) => execFileSync(process.env.AGENT_BROWSER_BIN || 'agent-browser',
    ['--session', session, '--args', '--force-color-profile=srgb', ...args], { encoding: 'utf8', timeout: 60_000, maxBuffer: 16 * 1024 * 1024 });
  const temp = mkdtempSync(join(tmpdir(), 'spinon-colors-'));
  const [path, shot] = ['scene.html', 'shot.png'].map(name => join(temp, name));
  const open = html => {
    writeFileSync(path, '<!doctype html><meta charset="utf-8">' + html);
    call('open', pathToFileURL(path).href);
  };
  const capture = () => {
    call('screenshot', shot);
    return decodeRgbaPng(readFileSync(shot));
  };
  try {
    return use({ call, open, capture });
  } finally {
    try { call('close'); } finally { rmSync(temp, { recursive: true, force: true }); }
  }
}

const pixel = (image, x, y) => [...image.getPixel(x, y)].slice(0, 3);

/** `[html의 스타일, body의 스타일]`마다 body의 상자가 있는 위쪽과 페이지의 배경만 있는 아래쪽의 색을 읽는다. */
export function measurePages(pages) {
  return withBrowser('pages', ({ call, open, capture }) => {
    call('open', 'about:blank');
    call('set', 'viewport', '360', '640', '1');
    return pages.map(([html, body]) => {
      open('<html style="' + html + '"><body style="margin:0;height:20px;' + body + '"></body></html>');
      const page = capture();
      return [pixel(page, 10, 10), pixel(page, 10, 60)];
    });
  });
}

export function measureColors(colors, bases, textColor, pages) {
  const result = withBrowser('colors', ({ call, open, capture }) => {
    const font = read('tests/fixtures/resources/c15/Ahem.ttf').toString('base64');
    const rows = useNames.flatMap(use => bases.map(base => [use, base]));
    open('<style>@font-face{font-family:Ahem;src:url(data:font/ttf;base64,' + font + ')}body{margin:0;color:' + textColor
      + '}div,p{position:absolute;box-sizing:border-box;margin:0;width:' + cell + 'px;height:' + cell + 'px}p{inset:0;font:' + cell + 'px/' + cell + 'px Ahem}</style>'
      + rows.map(([use, base], y) => colors.map((color, x) => '<div style="left:' + x * cell + 'px;top:' + y * cell + 'px;background-color:' + base
        + '"><p style="' + uses[use].style(color) + '">' + ({ text: 'X', underline: '\u00a0' }[use] ?? '') + '</p></div>').join('')).join(''));
    const size = [colors.length * cell, rows.length * cell];
    call('set', 'viewport', ...size.map(String), '1');
    call('eval', 'document.fonts.load("24px Ahem").then(()=>document.fonts.ready).then(()=>1)');
    const agent = JSON.parse(call('eval', 'navigator.userAgent'));
    assert.match(agent, /Chrome\/159\./);
    const image = capture();
    assert.deepEqual([image.width, image.height], size);
    const painted = Object.fromEntries(useNames.map(use => [use, bases.map(base => {
      const y = rows.findIndex(row => row[0] === use && row[1] === base);
      return colors.map((_, x) => pixel(image, x * cell + uses[use].at[0], y * cell + uses[use].at[1]));
    })]));
    return { agent, painted };
  });
  return { ...result, canvases: measurePages(pages) };
}
