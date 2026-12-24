import { crc32, deflateSync } from 'node:zlib';
import { generator } from './flex-tree-samples.mjs';

export const cell = [112, 88];

/** 네 칸의 색이 다른 48×48 PNG. 원래 크기로 그리면 보간하지 않는다. */
function picture() {
  const colors = [[201, 80, 122], [144, 219, 199], [36, 72, 120], [255, 173, 82]];
  const rows = Array.from({ length: 48 }, (_, y) => [0, ...Array.from({ length: 48 }, (_, x) => colors[(y < 24 ? 0 : 2) + (x < 24 ? 0 : 1)]).flat()]);
  const chunk = (type, data) => {
    const body = Buffer.concat([Buffer.from(type), data]);
    const [length, sum] = [data.length, crc32(body)].map(value => {
      const bytes = Buffer.alloc(4);
      bytes.writeUInt32BE(value);
      return bytes;
    });
    return Buffer.concat([length, body, sum]);
  };
  const header = Buffer.from([0, 0, 0, 48, 0, 0, 0, 48, 8, 2, 0, 0, 0]);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.from(rows.flat()))), chunk('IEND', Buffer.alloc(0))]);
}
/** 네 칸의 색이 다른 48×48 그림 */
export const source = 'data:image/png;base64,' + picture().toString('base64');

const radii = ['16px', '50%', '24px 4px', '40px / 12px', '999px', '0 30px 0 30px'];
const borders = ['', 'border:4px solid #244878;', 'border:solid #c9507a;border-width:2px 8px 5px 1px;', 'border:6px double #244878;'];
const image = style => '<img src="' + source + '" style="display:block;' + style + '">';
/** 자르는 상자 안에 넣을 내용 */
const contents = [
  '<div style="height:120px;background-color:#90dbc7"></div>',
  '<div style="height:30px;background-color:#90dbc7"></div><div style="height:60px;background-color:rgb(201 80 122 / .5)"></div>',
  '<div style="width:140px;height:100px;margin-left:-20px;border:12px solid #ffad52;background-color:#90dbc7"></div>',
  '<div style="width:70px;height:44px;overflow:hidden;border-radius:20px;background-color:#ffe9a8"><div style="height:60px;margin-left:24px;background-color:#c9507a"></div></div>',
  '<p style="color:#244878">XXXXXXXXXXXXXXXXXXXXXXXXXX</p>',
  '<p style="color:#ffffff"><mark style="color:#c9507a;background-color:#244878">XX XXX XX XXXX XX</mark></p>',
  image('width:120px;height:100px;object-fit:none'),
];
export const clipCards = [
  ...radii.flatMap(radius => borders.flatMap(border => contents.map(content =>
    '<section style="box-sizing:border-box;width:100px;height:70px;overflow:hidden;' + border + 'border-radius:' + radius + ';background-color:#edf2f7">'
    + content + '</section>'))),
  // overflow가 visible이면 자식이 둥근 모서리 밖으로 나온다.
  ...radii.flatMap(radius => ['<div style="height:62px;background-color:#90dbc7"></div>', '<p style="color:#c9507a">XXXXXXXXXXXXXXXXXXXXXXXXXX</p>'].map(content =>
    '<section style="box-sizing:border-box;width:100px;height:70px;border:4px solid #244878;border-radius:' + radius + '">' + content + '</section>')),
  // 이미지는 자신의 콘텐츠 상자에서 잘린다.
  ...radii.flatMap(radius => ['', 'padding:6px;', 'border:4px solid #244878;', 'border:3px solid #c9507a;padding:2px 9px 5px 1px;background-color:#ffe9a8;']
    .map(edges => image('width:48px;height:48px;' + edges + 'border-radius:' + radius))),
  ...radii.map(radius => image('box-sizing:border-box;width:80px;height:64px;object-fit:none;border:5px solid #244878;border-radius:' + radius)),
];
/** 잘린 자리에서 입력을 받는 요소를 확인할 문서와 점. 칸의 높이는 80px이다. */
export function clipHitSamples() {
  const next = generator(20270205);
  const pick = values => values[Math.floor(next() * values.length)];
  const number = limit => Math.floor(next() * limit * 4) / 4;
  return Array.from({ length: 48 }, () => {
    const [width, height] = [50 + number(60), 40 + number(38)];
    const child = pick(['height:200px', 'height:100%', 'height:60%;margin-left:-10px', 'width:80%;height:200px;border-radius:20px']);
    const html = '<div style="height:80px"><section style="box-sizing:border-box;overflow:hidden;width:' + width + 'px;height:' + height + 'px;'
      + pick(borders) + 'border-radius:' + pick(radii) + '"><article style="' + child + '"></article></section></div>';
    const near = limit => next() < 0.5 ? next() * 20 : limit - next() * 20;
    return { html, points: Array.from({ length: 48 }, () => [near(width), near(height)].map(value => Math.round(value * 100) / 100)) };
  });
}

export const styleSheet = 'body{margin:0}p{margin:0;font-family:Ahem;font-size:16px;line-height:20px}';
