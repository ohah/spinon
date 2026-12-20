import { verifyWidths } from './intrinsic-width-browser.mjs';

const styles = [
  '', 'white-space:nowrap', 'box-sizing:content-box', 'padding:0;border:0',
  'max-width:112px', 'min-width:106px', 'font-size:12px', 'word-break:break-all',
];

verifyWidths('text-intrinsic-width', styles.map(style => ({ style })));
