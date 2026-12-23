/** `<meta name="color-scheme">`의 값. `null`이면 쓰지 않는다. */
export const metas = [null, 'light', 'dark', 'light dark', 'dark light', 'only dark', 'light only', 'only dark light', 'Dark sepia', 'sepia', 'dark, light', 'only', 'normal'];
/** `html`의 스타일 */
export const roots = ['', 'color-scheme:light', 'color-scheme:dark', 'color-scheme:light dark', 'color-scheme:only light', 'color-scheme:dark only', 'color-scheme:light dark only', 'color-scheme:dark sepia'];
export const preferences = ['light', 'dark'];

/** 색을 잴 요소의 이름. 순서대로 문단, `light-dark()`, 안쪽에서 두 화면을 받는 요소, 어두운 화면만 받는 요소다. */
export const places = ['plain', 'pair', 'both', 'night'];
const pair = 'color:light-dark(#0a141e, #f0e6dc)';

/** `meta`와 `html`의 스타일을 정한 문서 */
export const page = (meta, root) => '<!doctype html><html style="' + root + '"><head><meta name="viewport" content="width=device-width">'
  + (meta === null ? '' : '<meta name="color-scheme" content="' + meta + '">') + '</head><body><p id="plain">X</p><p id="pair" style="' + pair
  + '">X</p><p id="both" style="color-scheme:light dark;' + pair + '">X</p><p id="night" style="color-scheme:dark;' + pair + '">X</p></body></html>';
