import { source as picture } from './rounded-clip-samples.mjs';

export const cell = [168, 72];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 4;
const hidden = 'visibility:hidden', visible = 'visibility:visible';
const box = 'background-color:#ffe9a8;border:3px solid #244878';
/** 숨긴 요소와 보이는 요소를 겹친 문서. 이름의 첫 글자로 입력을 받는 요소를 구별한다. */
export const visibilityCards = [
  '<p style="' + hidden + '">XX XX</p>', '<p style="' + hidden + ';' + box + '">XX XX</p>', '<p style="visibility:collapse">XX XX</p>',
  '<p>XX <mark style="' + hidden + '">XX</mark> XX</p>', '<p>XX<mark style="' + hidden + ';border:2px solid #c9507a;padding:0 4px">XX</mark>XX</p>',
  '<p style="' + hidden + '">XX <mark style="' + visible + '">XX</mark> XX</p>', '<p style="' + hidden + '">XX<mark style="' + visible + ';border:2px solid #c9507a">XX</mark>XX</p>',
  '<section style="' + hidden + ';' + box + ';padding:6px"><p style="' + visible + ';background-color:#90dbc7">XX</p></section>',
  '<section style="' + box + ';padding:6px"><article style="' + hidden + ';' + box + '">XX</article></section>',
  '<section style="' + hidden + '">XX<p style="' + visible + '">XX</p>XX</section>', '<section>XX<p style="' + hidden + '">XX</p>XX</section>',
  '<p style="text-decoration:underline">XX <mark style="' + hidden + '">XX</mark> XX</p>', '<p style="' + hidden + ';text-decoration:underline">XX <mark style="' + visible + '">XX</mark> XX</p>',
  '<section style="display:flex;' + hidden + '">XX<p style="' + visible + '">XX</p></section>', '<section style="display:flex">XX<p style="' + hidden + '">XX</p><p>X</p></section>',
  '<section style="display:grid;' + hidden + '">XX<p style="' + visible + '">XX</p></section>', '<section style="' + hidden + ';overflow:hidden;width:50px"><p style="' + visible + ';width:120px">XXXXXXX</p></section>',
  '<section style="' + hidden + ';box-shadow:0 0 0 4px #c9507a;border-radius:8px;width:60px">XX</section>', '<section style="padding:6px"><img alt="" src="' + picture + '" style="display:block;' + hidden + '"></section>',
  '<section style="' + hidden + '"><img alt="" src="' + picture + '" style="display:block;' + visible + '"></section>',
  '<ul style="' + hidden + '"><li>XX</li><li style="' + visible + '">XX</li></ul>', '<ul><li style="' + hidden + '">XX</li><li>XX</li></ul>', '<hr style="' + hidden + ';margin:0">',
  '<section style="display:flex"><button style="' + hidden + '">XX</button><button>XX</button></section>', '<p style="' + hidden + '"><mark>X<b style="' + visible + '">X</b>X</mark></p>', '<p><mark style="' + hidden + '">X<b style="' + visible + '">X</b>X</mark>X</p>',
];
/** 두 화면에서 함께 쓰는 스타일 */
export const styleSheet = 'body{margin:0;font-family:Ahem;font-size:16px;line-height:24px;color:#142a46}p,ul{margin:0}mark{color:#c9507a;background-color:#90dbc7}b{font-weight:normal}button{font-family:Ahem;font-size:16px;line-height:24px;color:#142a46;border:none;padding:0;background-color:#90dbc7}';
