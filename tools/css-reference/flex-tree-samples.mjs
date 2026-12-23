// 무작위로 겹친 Flex 상자를 만든다. 시드가 같으면 항상 같은 HTML이 나온다.
const lengths = ['10px', '24px', '40px', '70px', 'calc(12px + 8px)'];
const item = [
  [0.3, 'width', [...lengths, ...lengths, '25%', '60%', '100%', 'calc(50% + 6px)',
    'min-content', 'max-content', 'fit-content']],
  [0.2, 'height', ['12px', '30px', '50px', '50%', 'calc(10px + 9px)']],
  [0.15, 'min-width', ['0', '30px', '50%', '60px']],
  [0.15, 'max-width', ['20px', '50px', '70%']],
  [0.15, 'min-height', ['0', '20px', '40px']],
  [0.1, 'max-height', ['10px', '30px']],
  [0.45, 'flex', ['1', '2', 'none', '0 1 20px', '1 0 30px', '1 1 60px', '0 0 40px', '1 1 auto',
    '0 2 auto', '1 1 50%', '0 1 calc(20px + 10px)', '.4 .3 30px', '1 1 0']],
  [0.2, 'margin', ['2px', '0 4px', '3px 0 0 5px', '-3px 0', '0 -4px']],
  [0.2, 'padding', ['3px', '0 5px', 'calc(1px + 1px) 4px']],
  [0.1, 'box-sizing', ['content-box']],
  [0.12, 'overflow', ['hidden']],
  [0.12, 'order', ['-1', '1', '2']],
  [0.08, 'border', ['2px solid #244878']],
];
const container = [
  [0.4, 'flex-direction', ['column', 'column', 'row-reverse', 'column-reverse']],
  [0.4, 'flex-wrap', ['wrap', 'wrap', 'wrap-reverse']],
  [0.45, 'align-items', ['flex-start', 'center', 'flex-end', 'baseline', 'last baseline', 'stretch']],
  [0.2, 'justify-content', ['center', 'flex-end', 'space-between', 'space-around', 'space-evenly']],
  [0.2, 'align-content', ['flex-start', 'center', 'flex-end', 'space-between', 'space-around', 'space-evenly']],
  [0.2, 'gap', ['3px 4px', '3px calc(2px + 1px)']],
];
const image = [
  [0.5, 'width', ['16px', '30px', '50%', '60px']],
  [0.35, 'height', ['12px', '30px', '50%']],
  [0.25, 'max-width', ['20px', '50%']],
  [0.3, 'flex', ['none', '1', '0 0 30px', '1 1 auto']],
  [0.2, 'margin', ['2px', '0 3px']],
];
const automatic = ['margin:0 auto', 'margin:auto', 'margin-left:auto', 'margin-right:auto', 'margin-top:auto',
  'margin:0 8px 0 auto', 'margin:4px auto 6px -5px', 'margin:0 -7px 0 auto', 'margin:-3px auto',
  'margin:0 10%', 'margin:5% 8% 0 auto', 'margin:0 auto 0 calc(5% + 4px)', 'padding:10%', 'padding:0 20% 3px 5%',
  'margin:0 calc(10% - 3px)', 'padding:calc(4% + 2px) 5px', 'margin:0 -6%'];

// mulberry32
export function generator(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let value = Math.imul(state ^ (state >>> 15), state | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 2 ** 32;
  };
}

/**
 * 각 문서는 Flex 컨테이너에 넣을 항목 한 개에서 세 개이며 두 겹까지 겹친다.
 * blockMargins를 켜면 블록의 자식과 이미지에도 자동 여백을 넣는다. extra에는 상자에 더할 규칙을 넣는다.
 */
export function flexTrees(count, png, seed, blockMargins = false, extra = []) {
  const next = generator(seed);
  const pick = values => values[Math.floor(next() * values.length)];
  const declare = rules => rules
    .filter(([chance]) => next() < chance).map(([, name, values]) => name + ':' + pick(values));
  const repeat = (length, make) => Array.from({ length }, make).join('');

  function box(depth, inFlex) {
    const type = next();
    if (type < 0.16) {
      const style = ['display:block', ...declare(image)];
      if (blockMargins && next() < 0.3) style.push(pick(automatic));
      return '<img alt="" src="' + png + '" style="' + style.join(';') + '">';
    }
    const style = [...declare(item), ...declare(extra)];
    if (blockMargins && next() < 0.4) style.push(pick(automatic));
    else if (inFlex && next() < 0.14) style.push('margin-' + pick(['left', 'right', 'top', 'bottom']) + ':auto');
    let content;
    if (depth > 0 && type < 0.62) {
      style.push('display:flex', ...declare(container));
      content = repeat(pick([1, 2, 2, 3]), () => box(depth - 1, true));
    } else if (depth > 0 && type < 0.74) {
      content = repeat(next() < 0.4 ? 2 : 1, () => box(depth - 1, false));
    } else {
      content = pick(['H', 'HH', 'HHH HH', 'HH H', 'HH HH H', '']);
    }
    return '<div style="' + style.join(';') + '">' + content + '</div>';
  }
  return Array.from({ length: count }, () => repeat(pick([1, 2, 2, 3]), () => box(2, true)));
}
