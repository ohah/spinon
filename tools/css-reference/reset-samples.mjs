import { generator } from './flex-tree-samples.mjs';
import { read } from './flex-grid-width-checks.mjs';

/** 초기화 CSS의 파일 이름 */
export const resets = ['normalize', 'modern-normalize', 'bootstrap-reboot', 'tailwind-3-preflight', 'tailwind-4-preflight', 'sanitize', 'the-new-css-reset', 'destyle', 'ress'];
export const cell = [240, 200];
export const scale = 2.625;
/** 글꼴만 같게 하고 나머지는 초기화 CSS를 따른다. Chrome은 브라우저의 언어에 따라 10px보다 작은 글자를 키우므로 뿌리의 글자를 키운다. */
export const resetStyle = 'html{font-size:28px!important}body{color:#142a46}';
const image = 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABAAAAAKCAYAAAC9vt6cAAAAF0lEQVR4nGNQ8aj4TwlmGDVg1ABqGAAAefwt8BHPdZAAAAAASUVORK5CYII=';

/** 흔히 쓰는 요소를 무작위로 늘어놓은 문서. `css`는 초기화 CSS의 이름이고 `html`은 본문이다. */
export function resetPages({ count = 6, seed = 1 } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const words = ['XX', 'XXX X', 'XX XXXX', 'X XX XXX XX', 'XXXXX'];
  const inline = () => pick([
    () => pick(words), () => pick(words), () => '<b>' + pick(words) + '</b>', () => '<strong>X</strong>', () => '<em>XX</em>', () => '<small>' + pick(words) + '</small>',
    () => 'X<sub>XX</sub>', () => 'X<sup>X</sup>', () => '<code>' + pick(words) + '</code>', () => '<kbd>XX</kbd>', () => '<mark>XX</mark>', () => '<u>XXX</u>', () => '<s>XX</s>', () => '<label>XX</label>', () => '<cite>XX</cite>',
    () => '<img src="' + image + '" width="16" height="12">', () => '<button>' + pick(words) + '</button>', () => '<button disabled>XX</button>', () => '<button style="border:1px solid #c9507a;background:#ffe9a8">XX</button>',
  ])();
  const text = () => Array.from({ length: pick([1, 2, 3]) }, inline).join(' ');
  const block = depth => pick([
    ...[1, 2, 3, 4, 5, 6].map(level => () => '<h' + level + '>' + text() + '</h' + level + '>'),
    ...Array(6).fill(() => '<p>' + text() + '</p>'), () => '<hr>', () => '<pre>' + pick(words) + '\n X</pre>', () => '<address>' + text() + '</address>', () => '<p hidden>XX</p>',
    () => '<ul>' + '<li>XX</li>'.repeat(pick([1, 2, 3])) + '</ul>', () => '<ol><li>XX</li><li>' + text() + '</li></ol>', () => '<dl><dt>XX</dt><dd>' + text() + '</dd></dl>', () => '<menu><li>X</li></menu>',
    () => '<blockquote>' + (depth ? block(depth - 1) : 'XX') + '</blockquote>', () => '<figure><img src="' + image + '" width="24" height="16"><figcaption>XX</figcaption></figure>',
    () => '<' + pick(['section', 'article', 'header', 'nav', 'div']) + ' style="background:#bee3f8;' + pick(['', 'padding:6px', 'border-width:2px', 'border:2px solid']) + '">' + (depth ? block(depth - 1) + block(0) : text()) + '</div>',
  ])();
  return resets.flatMap(css => Array.from({ length: count }, () => ({ css, html: Array.from({ length: pick([3, 4, 5]) }, () => block(1)).join('') })));
}

/** 화면에 넣을 본문. 초기화 CSS 뒤에 글꼴을 정한다. Ahem에는 굵거나 기울인 글꼴이 없어서 브라우저마다 다르게 흉내 낸다. */
export const page = ({ css, html }) => '<style>' + read('tests/fixtures/css/resets/' + css + '.css') + '</style><style>*{font-family:Ahem!important;font-weight:400!important;font-style:normal!important}</style>' + html;
