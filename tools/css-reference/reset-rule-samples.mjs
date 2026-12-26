import { generator } from './flex-tree-samples.mjs';

export const cell = [176, 136];
export const scale = 2.625;
export const ruleStyle = 'body{margin:0;font:16px/24px Ahem;color:#142a46}p{margin:4px 0}i{font-style:normal}button{font-family:Ahem}';
const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';

const lines = '<div class="a">XX <span class="b">XX <i class="c">X</i></span></div><p class="c">X <span class="a">XX</span></p><div class="b"><p>XX</p><p class="a">X</p></div>';
/** 무작위 문서에서는 드문 것 */
const cases = [
  // 줄 안의 요소가 겹친 자리에서는 위에 그린 것이 입력을 받는다
  ['span{cursor:pointer;background:#bee3f8}i{cursor:help;padding:6px;margin-left:-12px;background:#fefcbf}', '<p>XX <span>XX<i>X</i>XX</span> X</p><p><i>X</i> <span>X</span></p>'],
  ['span{padding:14px 4px;background:#bee3f8;cursor:wait}', '<p style="cursor:pointer">X <span>X</span> X<br>X <span>X</span> XX<br>XXX <span>X</span></p>'],
  // 입력을 받지 않는 요소와 그 안에서 다시 받는 요소
  ['p{pointer-events:none}span{pointer-events:auto;cursor:pointer}', '<div style="background:#bee3f8;cursor:help"><p>XX <span>XX</span> X</p></div><p>X</p>'],
  ['span{pointer-events:none;cursor:wait}i{pointer-events:auto}', '<p style="cursor:move">XX <span>XX <i>X</i> X</span> X</p>'],
  ['.top{position:absolute;left:20px;top:10px;width:90px;height:60px;background:#90cdf4;opacity:.5;pointer-events:none}button{cursor:pointer}', '<p>XX <button>XX</button> XX</p><p>XXXXX</p><div class="top">X</div>'],
  ['div{pointer-events:none}img{pointer-events:auto;cursor:crosshair}', '<p style="cursor:text">X</p><div style="margin-top:-28px;background:#fefcbf"><img src="' + image + '" width="40" height="30"> XX</div>'],
  // 음수 층은 새 쌓임 맥락 뒤로 가지 않는다
  ...['div', 'span'].flatMap(tag => ['', 'isolation:isolate', 'isolation:auto', 'isolation:isolate;z-index:1'].map(style => ['.under{position:relative;z-index:-1;top:6px;background:#fc8181}.out{background:#bee3f8;' + style + '}', '<p style="background:#fefcbf">X <' + tag + ' class="out">XX <span class="under">XX</span></' + tag + '></p>'])),
  // 밑줄이 글자의 획을 피하지 않는다
  ['u{text-decoration-thickness:3px}.x{text-decoration-skip-ink:none}', '<p><u>XpXp</u> <u class="x">XpXp</u></p><p class="x"><u>Xp</u></p><p><u>Xp<b style="font-weight:400" class="x">pX</b></u></p>'],
  // 층의 순서
  ['@layer one,two;@layer two{.a{background:#fc8181}}@layer one{.a{background:#bee3f8!important}.b{padding:4px}}.b{background:#fefcbf}', lines],
  ['@layer one{@layer in{.a{color:#c53030;background:#fed7d7}}.a{color:#2f855a}}@layer one.in{.a{padding:6px}}@layer{.a{border:2px solid}}', lines],
  ['@layer one{.a{background:#bee3f8}}@layer two{.a{background:revert-layer;padding:4px}}.b{background:#fefcbf}', lines],
  ['@layer one{button{background:#fc8181}}@layer two{.b{background:revert-layer}.c{background:revert}}', '<button>X</button> <button class="b">X</button> <button class="c">X</button>'],
  ['@layer one{button{border-width:5px;background:#fc8181}}button{background:revert-layer;&.b{border-width:revert-layer}.c &{border:revert}}', '<button>X</button> <button class="b">X</button><p class="c"><button>X</button></p>'],
  // 중첩 규칙
  ['.a{background:#bee3f8;& .b{background:#fefcbf}.c &{background:#fed7d7}&.a{padding:4px}+p{border:1px solid}color:#c53030}', lines],
  ['.b{>p{background:#bee3f8;&:last-child{background:#fefcbf;@media (min-width:1px){border:1px solid}}}@supports (display:grid){padding:6px}}', lines],
];

/** 초기화 CSS와 구성 요소에 쓰는 규칙을 무작위로 섞은 문서를 만든다. `css`는 스타일시트이고 `html`은 본문이다. */
export function rulePages({ count = 120, seed = 20291228 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const list = (counts, make) => Array.from({ length: pick(counts) }, make);
  const cursors = ['pointer', 'default', 'text', 'not-allowed', 'wait', 'grab', 'crosshair', 'move', 'help', 'auto'];
  const declaration = () => pick([
    () => 'background:' + pick(['#bee3f8', '#fefcbf', '#fed7d7', '#c6f6d5', 'none']), () => 'color:' + pick(['#c53030', '#2f855a', '#2b6cb0']),
    () => 'padding:' + pick(['4px', '2px 8px', '0']), () => 'border:' + pick(['2px solid', '1.4px solid #2f855a', '0']), () => 'margin:' + pick(['4px 0', '0 6px', '-4px 0 0']),
    () => 'cursor:' + pick(cursors), () => 'cursor:' + pick(cursors), () => 'pointer-events:' + pick(['none', 'none', 'auto']), () => 'font-size:' + pick(['12px', '22px']),
    () => 'isolation:' + pick(['isolate', 'auto']), () => 'position:relative;z-index:' + pick(['-1', '0', '1']) + ';top:' + pick(['-4px', '5px']),
  ])();
  const important = () => next() < .12 ? '!important' : '';
  const body = () => list([1, 2, 3], () => declaration() + important()).join(';');
  const selector = () => pick(['.a', '.b', '.c', 'p', 'div', 'span', 'i', '.a span', '.b>p', ':where(.a)', ':is(p,.c)', 'p:first-child', '.a+p', '.b .a', 'div,p']);
  const media = () => pick(['screen', 'print', '(min-width:100px)', '(max-width:100px)', '(hover:hover)', '(hover:none)', '(any-pointer:fine)', '(pointer:coarse)', '(prefers-reduced-motion:no-preference)', '(prefers-reduced-motion:reduce)',
    'not all and (monochrome)', '(prefers-color-scheme:dark)', '(100px<=width<500px)', 'only screen and (color)', '(update:fast) and (scripting)', '(forced-colors:active),(min-height:1px)', '(prefers-contrast:more)', '(nonsense)', 'not (nonsense)']);
  const supports = () => pick(['(display:grid)', 'not (display:grid)', '(display:flex) and (color:red)', '(nonsense:1)', 'not (nonsense:1)', '(nonsense:1) or (--x:1)', 'selector(p>i)', 'selector(p::nonsense)', '(cursor:pointer)', '(isolation:isolate) and (not (cursor:nonsense))']);
  const nested = depth => pick([
    () => declaration(), () => declaration(), () => '& ' + selector() + '{' + body() + '}', () => '&' + pick(['.a', '.b', ':first-child', ':last-child']) + '{' + body() + '}', () => '>' + pick(['p', 'span', 'i']) + '{' + body() + '}',
    () => pick(['.a', '.b', 'div']) + ' &{' + body() + '}', () => '@media ' + media() + '{' + body() + '}', () => '@supports ' + supports() + '{' + body() + '}', () => depth ? '&{' + inside(depth - 1) + '}' : body(),
  ])();
  const inside = depth => list([1, 2, 3], () => nested(depth)).map(text => text.endsWith('}') ? text : text + ';').join('');
  const rule = () => next() < .4 ? selector() + '{' + inside(1) + '}' : selector() + '{' + body() + '}';
  const rules = () => list([1, 2, 3], rule).join('');
  const group = () => pick([
    rules, rules, () => '@media ' + media() + '{' + rules() + '}', () => '@supports ' + supports() + '{' + rules() + '}',
    () => '@layer ' + pick(['one', 'two', 'one.in']) + '{' + rules() + '}', () => '@layer one{@layer in{' + rules() + '}' + rules() + '}', () => '@layer{' + rules() + '}', () => '@layer two,one;' + '@layer one{' + rules() + '}',
  ])();
  const inline = depth => pick([
    ...Array(4).fill(() => pick(['X', 'XX', 'XXX X'])), ...Array(3).fill(() => { const tag = pick(['span', 'span', 'i']); return '<' + tag + ' class="' + pick(['a', 'b', 'c']) + '">' + (depth ? text(depth - 1) : 'XX') + '</' + tag + '>'; }), () => '<button>X</button>', () => '<img src="' + image + '" width="16" height="12">', () => 'X<br>X',
  ])();
  const text = depth => list([1, 2, 3], () => inline(depth)).join(' ');
  const block = () => pick([
    ...Array(3).fill(() => '<p class="' + pick(['a', 'b', 'c']) + '">' + text(1) + '</p>'), () => '<div class="' + pick(['a', 'b', 'c']) + '"><p>' + text(1) + '</p>' + text(0) + '</div>', () => '<div class="' + pick(['a', 'b']) + '">' + text(1) + '</div>',
  ])();
  const random = Array.from({ length: count - cases.length }, () => ({ css: list([2, 3], group).join(''), html: list([2, 3], block).join('') }));
  return [...cases.map(([css, html]) => ({ css, html })), ...random];
}
