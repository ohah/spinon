/** 카드의 크기 */
export const cell = [90, 66];
/** 가로와 세로로 몇 픽셀마다 입력을 받는 요소를 확인할지 */
export const step = 2;
export const cardStyle = 'body{margin:0}p,section,b,kbd{margin:0;font:10px/30px Ahem}kbd{display:inline-block;background-color:#90dbc7}b{font-weight:normal;background-color:#ffe9a8}';

/** 글자가 없는 줄의 빈 곳이 상자의 모서리와 넘친 줄에 걸치는 문단. 부모는 `section`, 글을 담은 상자는 `p`이다. */
export const lineCards = [
  // 줄이 하나인 둥근 상자
  '<p style="height:24px;width:80px;border-radius:50%">XXXX</p>',
  '<p style="height:24px;border:3px solid #c9507a;border-radius:50%;width:70px">XXXX</p>',
  '<p style="height:6px;width:80px;border-radius:12px">XXXX</p>',
  '<p style="height:16px;width:60px;margin:9px 0 0 9px;border:4px solid #c9507a;border-radius:20px 4px;padding:3px;text-align:right">XX</p>',
  '<p style="height:20px;width:80px;border-radius:50%;text-align:center">X<b>XX</b>X</p>',
  '<p style="height:18px;width:70px;border:3px solid #c9507a;border-radius:50%">X<kbd style="width:22px;height:9px"></kbd>X</p>',
  // 상자 밖으로 넘친 줄
  '<p style="height:28px;width:60px">XX<br>XX</p>',
  '<p style="height:28px;width:60px;border-radius:50%">XXX<br>XX</p>',
  '<p style="height:5px;padding:3px 7px;width:40px">XX<br>XX</p>',
  '<p style="width:15px;height:50px;white-space:nowrap">XXXX</p>',
  '<p style="width:15px;height:50px;white-space:nowrap;direction:rtl;margin-left:40px">XXXX</p>',
  '<p style="height:0">XX</p>',
  '<p style="height:9px;width:0">XX</p>',
  '<p style="height:14px;width:60px;overflow:hidden;border-radius:9px">XX<br>XX</p>',
  // 앞뒤의 글과 블록이 겹치면 줄의 빈 곳이 블록의 배경보다 위에 있다.
  '<section style="height:5px">XX<p style="margin-top:-20px;width:60px;height:30px;background-color:#bee3f8"></p></section>',
  '<section style="height:12px;border-radius:9px">XX<p style="margin:-9px 0 0 6px;width:50px;height:14px;background-color:#bee3f8"></p>XXX</section>',
  '<section style="height:40px;border-radius:50%;width:80px"><p>XXXXXX</p></section>',
];
