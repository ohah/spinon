import { verifyBoxes } from './box-baseline-browser.mjs';
import { read } from './flex-grid-width-checks.mjs';

const png = read('tests/fixtures/css/c14/block-intrinsic-size.html').toString().match(/src="([^"]+)"/)[1];
const contents = {
  text: 'HHH',
  wrap: 'HHH HH HH',
  inline: 'H<span style="font-size:12px">HH</span>',
  blocks: '<div>HHH HH</div><div>HH</div>',
  mixed: 'HHH<div>HH</div>H',
  margins: '<p style="margin:12px 0">HH</p><p style="margin:4px 0">H</p>',
  nested: '<div style="padding:3px"><div>HH</div></div>',
  percent: '<div style="height:50%">HH</div>',
  flex: '<div style="display:flex;gap:4px"><div>HH</div><div>H</div></div>',
  image: '<img alt="" src="' + png + '" style="display:block"><div>HH</div>',
  hidden: 'HHH<div style="display:none">H</div>',
  empty: '',
};
const sizes = {
  auto: '',
  tall: 'height:90px',
  odd: 'height:91px',
  short: 'height:20px',
  minimum: 'min-height:90px',
  maximum: 'max-height:30px',
  percent: 'height:75%',
  padding: 'height:90px;padding:2px 8px 10px',
  content: 'height:90px;box-sizing:content-box',
  clip: 'height:90px;overflow:hidden',
};
const layouts = {
  block: 'display:block;height:120px',
  stretch: 'display:flex;height:100px',
  column: 'display:flex;flex-direction:column;height:130px',
  center: 'display:flex;height:100px;align-items:center',
  baseline: 'display:flex;align-items:baseline',
  last: 'display:flex;align-items:last baseline',
};
const samples = [];
for (const [tag, display, names] of [
  ['button', 'block', Object.keys(contents)],
  ['button', 'inline-block', ['text', 'blocks']],
  ['button', 'flex', ['text']],
  ['button', 'flex;flex-wrap:wrap', ['text']],
  ['button', 'flex;flex-direction:column', ['text']],
  ['div', 'block', ['text', 'blocks', 'mixed']],
]) {
  for (const content of names) {
    for (const size of Object.keys(sizes)) {
      for (const layout of Object.keys(layouts)) {
        // 블록 부모에 놓인 inline-block 버튼은 아직 배치하지 않는다.
        if (display === 'inline-block' && layout === 'block') continue;
        // 높이가 자동인 글자 상자를 줄보다 낮게 만드는 조합도 아직 배치하지 않는다.
        const row = display === 'flex' || display.endsWith('wrap');
        if (row && size === 'short' || (row || tag === 'div' && content === 'text') && size === 'maximum') continue;
        samples.push({ tag, display, content, size, layout });
      }
    }
  }
}

const peer = { style: 'font-family:Ahem;font-size:32px;line-height:60px', text: 'H' };
verifyBoxes('button-content-alignment', samples, {
  rules: [['display'], ['size', 'sizes']],
  tables: { contents, sizes, layouts },
  container: 'width:240px',
  peers: { baseline: peer, last: peer },
});
