import { generator } from './flex-tree-samples.mjs';

export { cardStyle, cell, scale, step } from './inline-white-space-samples.mjs';

/** 문단과 `direction`이 다른 인라인 요소에 좌우가 다른 여백과 테두리를 준 카드. `nests`이면 요소를 세 겹까지 겹친다. */
export function directionCards({ count = 240, seed = 20291215, nests = false } = {}) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const maybe = (chance, text) => next() < chance ? text : '';
  const word = () => pick(['X', 'XX', 'XXX', 'XXXX', '水火', 'XX,', '(XX)']);
  const words = count => Array.from({ length: count }, word).join(' ');
  const edges = () => pick(['padding:0 9px 0 3px', 'padding:0 0 0 9px', 'padding:0 9px 0 0', 'border-style:solid;border-width:0 5px 0 2px', 'margin:0 8px 0 0', 'margin:0 0 0 8px;padding:0 4px', 'border-right:6px solid #244878;border-radius:0 6px 6px 0']);
  const element = depth => {
    const style = ['direction:' + pick(['rtl', 'rtl', 'ltr']), maybe(0.85, edges()), maybe(0.1, 'white-space:' + pick(['nowrap', 'pre-wrap']))].filter(Boolean).join(';');
    const name = pick(['b', 'code', 'em']);
    return '<' + name + ' style="' + style + '">' + (nests && depth < 3 && next() < 0.5 ? run(depth + 1) : maybe(0.1, ' ') + words(pick([1, 2, 3, 4])) + maybe(0.1, ' ')) + '</' + name + '>';
  };
  const run = depth => Array.from({ length: pick([1, 2, 3]) }, (_, i) => (i ? pick([' ', ' ', '']) : '') + (next() < 0.35 ? words(pick([1, 2])) : element(depth))).join('');
  return Array.from({ length: count }, () => {
    const style = ['width:' + pick([44, 61, 80, 97, 110, 133]) + 'px', maybe(0.4, 'direction:rtl'), maybe(0.25, 'text-align:' + pick(['center', 'right', 'left', 'justify']))].filter(Boolean).join(';');
    return '<ul><section style="' + style + '">' + run(0) + '</section></ul>';
  });
}

/** 시작하는 여백만 앞줄에 남거나, 줄바꿈 뒤에 끝나는 여백만 있는 카드 */
const edgeCards = ['ltr', 'rtl'].flatMap(outer => ['ltr', 'rtl'].flatMap(inner => ['padding:0 9px 0 3px', 'padding:0 9px 0 0', 'padding:0 0 0 9px', 'margin:0 8px 0 0;padding:0 4px', 'margin:0 0 0 8px;padding:0 4px'].flatMap(edges => {
  const own = text => '<b style="direction:' + inner + ';' + edges + '">' + text + '</b>';
  return ['XXXXX ' + own(' XXXXX XX') + ' X', 'XXXX ' + own(' <em style="padding:0 5px 0 0"> XXXXX</em>'), 'XXXXX ' + own(' <em style="direction:rtl;padding:0 5px 0 0"> <code>XXXXX</code></em>'), 'XXXXXX ' + own(' <em>XXX</em> XX'), 'XXXXXX ' + own(' ' + own(' <em>XXX</em>')), 'XXX' + own('XX<br><em></em>'), own('XX<br><em></em>') + ' ']
    .map(content => '<ul><section style="width:61px;direction:' + outer + '">' + content + '</section></ul>');
})));
export const cards = [...new Set([...edgeCards, ...directionCards(), ...directionCards({ count: 120, seed: 20291216, nests: true })])];
/**
 * 배율이 있는 화면에서 보는 카드. 오른쪽에서 왼쪽으로 쓰는 줄의 끝에 보존한 공백이 남으면 Chrome은 둥근 요소의 배경을
 * 모난 채로 칠한다. 아직 따르지 않으므로 뺀다.
 */
export const scaledCards = cards.filter((html, i) => i % 6 === 0 && !/radius[^"]*pre-wrap/.test(html));
