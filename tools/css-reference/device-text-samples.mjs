// 배율이 1보다 큰 화면에서 글줄의 자리를 비교하는 조건
import { aligns, contents as wholeContents, heights as wholeHeights, places } from './line-position-samples.mjs';
import { listCards } from './list-samples.mjs';
import { visibilityCards } from './visibility-samples.mjs';

export const scales = [2.625, 3];

/** 크기는 글자의 위아래 끝이 픽셀의 반에 걸리지 않는 값만 쓴다. */
export const contents = Object.fromEntries(Object.entries(wholeContents).map(([name, html]) => [name, html.replaceAll('font-size:25px', 'font-size:24px')]));
export const heights = { ...wholeHeights, normal: 'line-height:normal' };
export const sizes = { small: 'font-size:10px', body: 'font-size:14px', large: 'font-size:16px' };

export const samples = scales.flatMap(scale => Object.keys(contents).flatMap(content => Object.keys(heights).flatMap(height =>
  Object.keys(sizes).flatMap(size => ['whole', 'most'].map(place => ({ scale, content, height, size, place }))))))
  .map((sample, i) => ({ ...sample, align: i % 3 ? 'start' : 'center' }));
export const tables = { contents, heights, sizes, places, aligns };
export const card = ({ content, height, size, place, align }) => [
  ["font-family:Ahem,'Noto Sans KR'", heights[height], sizes[size], places[place], aligns[align]].filter(Boolean).join(';'),
  contents[content],
];

/** 글자가 입력을 받는 높이를 잴 크기. ascent와 descent가 정확히 반 픽셀로 끝나는 크기는 뺀다. */
export const hitSizes = [10, 11, 12, 13, 14, 16, 17, 18, 22, 24];

const inline = (style, text) => '<span style="' + style + '">' + text + '</span>';
/** 배경과 선, 목록의 표시까지 색을 비교할 문서 */
export const cards = [
  ...['1.5', '1.37', '20.7px', 'normal'].flatMap(height => [
    'XX ' + inline('background-color:#90dbc7;padding:0 4px', 'XX') + ' X',
    'XX ' + inline('background-color:#90dbc7;border:1px solid #244878;padding:2px 4px', 'XX') + ' X',
    'X ' + inline('font-size:24px;background-color:#ffe9a8', 'X') + ' ' + inline('font-size:10px;background-color:#90dbc7', 'XX'),
    '<u>XX</u> X <s>XX</s> <span style="text-decoration:overline underline">X</span>',
    'XX XX XX ' + inline('background-color:#ffe9a8;padding:0 3px;letter-spacing:1.3px', 'XX XX XX X'),
    '<span style="font-size:10px;text-decoration:underline 2px">XX</span> ' + inline('line-height:31.3px;background-color:#ffe9a8', 'X'),
  ].map(html => '<p style="line-height:' + height + '">' + html + '</p><p style="line-height:' + height + '">X</p>')),
  ...visibilityCards.filter(html => !html.includes('<img')),
  ...listCards,
];
export const cell = [240, 96];
/** Ahem의 위아래 끝이 픽셀의 반에 걸리지 않는 크기만 쓴다. */
export const styleSheet = 'body{margin:0;font-family:Ahem;font-size:16px;line-height:1.5;color:#142a46}p,ul,ol,menu{margin:0}mark{color:#142a46;background-color:#90dbc7}button{font-family:Ahem;font-size:16px;line-height:24px;color:#142a46;border:3px solid #244878;padding:4px;background-color:#ffe9a8}';
