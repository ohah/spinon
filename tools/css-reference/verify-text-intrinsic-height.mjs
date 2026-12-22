import { verifyWidths } from './intrinsic-width-browser.mjs';

const variants = [];
for (const height of ['auto', 'min-content', 'max-content', 'fit-content']) {
  for (const markup of ['HHH HH HH', 'H<span>HH</span> <span style="font-size:12px">HH</span> HH']) {
    variants.push({ style: 'height:' + height, markup });
  }
}
const controls = [
  ['block', 'width:86px', ''],
  ['block', 'width:50%', ''],
  ['block', 'width:calc(50% + 4px)', ''],
  ['block', 'width:200px;min-height:64px', ''],
  ['block', 'width:84px;max-height:48px', ''],
  ['block', 'width:84px;min-height:75px;max-height:48px', ''],
  ['block', 'width:84px;box-sizing:content-box;min-height:92px', ''],
  ['flex', 'width:180px', 'height:96px;align-items:stretch'],
  ['flex', 'width:180px;align-self:stretch', 'height:96px'],
  ['flex', 'width:180px;min-height:54px', 'height:96px;align-items:stretch'],
  ['flex', 'width:180px', 'height:24px;align-items:stretch'],
  ['column', 'width:84px', 'height:130px'],
  ['column', 'width:84px;flex-grow:1', 'height:130px'],
  ['column', 'width:84px', 'height:42px'],
  ['column', 'width:84px;min-height:0', 'height:42px'],
  ['column-reverse', 'width:84px;flex-shrink:0', 'height:42px'],
];
const limits = [];
for (const tag of ['button', 'div']) {
  for (const height of ['min-content', 'max-content', 'fit-content']) {
    for (const [layout, size, container] of controls) {
      limits.push({ tag, layout, width: 'auto', parent: 200, container,
        style: size + ';height:' + height, markup: 'HHH HH HH' });
    }
  }
}
verifyWidths('text-intrinsic-height', variants, true, limits);
