import { verifyWidths } from './intrinsic-width-browser.mjs';

const content = [
  "H<span>HH</span> HH HH",
  "<span>HHH <b>H</b>H</span> <em>HH</em>",
  "HHH <span>  HH </span> HH",
  "HHH<span class=\"hidden\">HHHHHH</span> HH HH",
  "H<span style=\"font-size:12px\">HH</span> HH HH",
  "<span>H<i style=\"font-size:20px\">HH</i></span> HH HH",
  "H<span style=\"font-size:20px\">H<b style=\"font-size:12px\">H</b></span> HH HH",
  "<strong>HHH</strong> <em>HH</em> <i>HH</i>"
];

verifyWidths('inline-intrinsic-width', content.map(markup => ({ markup })), true);
