/** 배경과 글자, 테두리, 밑줄에 쓰는 색. 색 공간과 반투명한 값, 범위를 벗어난 값을 섞는다. */
export const colors = [
  'rgb(18 52 86)', 'rgba(18,52,86,.5)', '#12345680', '#1234', 'rgb(0 0 0 / 25%)', 'rgb(255 255 255 / .3)', 'rgb(100% 50% 0%)',
  'rgb(12.5 200.7 33.3)', 'rgb(0 128 255 / 0)', 'rgb(0 0 0 / .6)', 'rgb(200 30 90 / .996)', 'hsl(200 80% 40%)', 'hsla(200,80%,40%,.4)',
  'hsl(33.3 66.6% 55.5%)', 'hsl(120 100% 25%)', 'hwb(120 20% 30%)', 'hwb(20 40% 90%)', 'lab(50% 40 -60)', 'lab(80% 100 50)',
  'lab(30% -80 40 / 60%)', 'lch(60% 80 40)', 'lch(70% 130 150)', 'oklab(60% .1 -.15)', 'oklab(80% -.2 .1)', 'oklch(70% .15 200)',
  'oklch(65% .25 30)', 'oklch(90% .3 140)', 'oklch(45% .31 264)', 'oklch(62.8% .2577 29.23)', 'oklch(.7 .1 none)', 'oklch(80% .4 30 / .35)',
  'color(srgb .2 .4 .6)', 'color(srgb 1.2 -.1 .5)', 'color(srgb-linear .2 .4 .6)', 'color(display-p3 1 0 0)', 'color(display-p3 0 1 0)',
  'color(display-p3 .3 .5 .9)', 'color(display-p3 1 .4 0 / .5)', 'color(a98-rgb .4 .8 .2)', 'color(prophoto-rgb .4 .8 .2)',
  'color(rec2020 .4 .8 .2)', 'color(xyz .3 .4 .2)', 'color(xyz-d50 .3 .4 .2)', 'color(xyz-d65 .1 .1 .6)', 'color-mix(in srgb, red, blue)',
  'color-mix(in oklab, red 30%, #00f)', 'color-mix(in oklch, #c9507a, transparent 40%)', 'color-mix(in srgb, currentColor, white)',
  'currentColor', 'rgb(from #c9507a r g b / .5)', 'oklch(from #c9507a calc(l * 1.2) c h)', 'hsl(from #c9507a h s 30%)', 'rebeccapurple',
  'transparent', 'color(srgb none .5 1)', 'rgb(none 100 200)', 'hsl(none 50% 50%)',
];
/** 색을 칠하는 바탕 */
export const bases = ['#ffffff', '#000000', '#90dbc7'];
/** `currentColor`가 가리키는 색 */
export const textColor = '#c9507a';

/** 페이지 전체에 칠하는 배경. `[html의 스타일, body의 스타일]`이다. */
export const pages = [
  ['', ''], ['', 'background-color:rgba(200,100,50,.5)'], ['background-color:rgba(200,100,50,.5)', ''],
  ['background-color:rgba(200,100,50,.5)', 'background-color:rgba(0,0,255,.3)'], ['background-color:#90dbc7', 'background-color:rgba(0,0,255,.3)'],
  ['', 'background-color:oklch(70% .15 200)'], ['background-color:oklch(80% .4 30 / .35)', ''], ['', 'background-color:hsl(120 100% 25%)'],
  ['background-color:transparent', 'background-color:color(display-p3 1 .4 0 / .5)'], ['color:#c9507a', 'background-color:currentColor'],
  ['color-scheme:dark', ''], ['color-scheme:dark', 'background-color:rgba(255,255,255,.2)'],
  ['color-scheme:dark;background-color:rgba(200,100,50,.5)', 'background-color:#90dbc7'], ['', 'background-color:rgb(0 0 0 / 0)'],
  // 오래된 형식이 아니면 alpha를 8비트로 반올림하지 않는다.
  ['background-color:color(srgb 0 0 0 / .3)', 'background-color:oklch(0% 0 0 / .12)'],
];
