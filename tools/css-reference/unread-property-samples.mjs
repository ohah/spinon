/** 화면의 크기(CSS px) */
export const cell = [240, 300];
export const contentStyle = 'body{margin:6px;font:12px/16px sans-serif;color:#142a46}p,ul,pre,h1{margin:0 0 6px}h1{font-size:16px;line-height:20px}ul{padding-left:20px}'
  + '.f,.g{display:flex;gap:6px;margin:0 0 6px}.g{display:grid;grid-template-columns:1fr 1fr}.f *,.g *{padding:3px;background-color:#bee3f8}.r{position:relative;height:30px;border:2px solid #c9507a;border-radius:8px;background-image:linear-gradient(90deg,#ffe9a8,#90dbc7)}'
  + '.a{position:absolute;right:4px;bottom:-6px;width:30px;background-color:#a9d18e;opacity:.7;outline:2px dashed #244878}.s{height:34px;overflow:auto;scrollbar-width:none;box-shadow:0 2px 6px #888}img{width:20px;height:14px;object-fit:cover}';
/** 글과 목록, 배치, 이미지와 스크롤 상자를 하나씩 담은 문서 */
export const content = '<h1>제목 Title</h1><p>글자 text (괄호) <b>굵게</b> <i>italic</i> <u>jumping 밑줄</u> <small>작게</small>「말」、 fi 12</p>'
  + '<ul><li>하나</li><li>둘</li></ul><div class="f"><span>가</span><span>나 b</span></div><div class="g"><span>a</span><span>b</span><span>c</span><span>d</span></div>'
  + '<div class="r">상자<div class="a">위</div></div><pre>pre  two\n  x</pre><div class="s"><p>스크롤</p><p>둘째</p><p>셋째</p></div>'
  + '<p dir="rtl">abc אבג 12</p><p><button>단추</button> <button style="border:1px solid">b</button> x<img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAFElEQVR4nGP4z8DwHwQZGBj+gwkARWMG+hKcwZUAAAAASUVORK5CYII=">y</p>';

/** 속성마다 받을 수 있는지 확인해 볼 값 */
export const values = [
  'none', 'auto', 'normal', 'all', 'both', 'avoid', 'always', 'stable', 'stable both-edges', 'wrap', 'nowrap', 'balance', 'pretty', 'start', 'end', 'middle', 'center', 'left', 'right', 'under', 'under left', 'over', 'before', 'after',
  'block', 'inline', 'inline-size', 'size', 'x', 'y', 'both proximity', 'y mandatory', 'smooth', 'contain', 'content', 'content-box', 'fill-box', 'stroke-box', 'border-box', 'visible', 'hidden', 'fixed', 'inert',
  '0', '1', '2', '3', '10px', '50%', '10px 20px', '200%', '100%', '1s', '2s', '2s 1s', 'red', '3px solid red', 'solid', 'thick', 'dot', 'filled circle', 'open dot', '"x"', '"wght" 700', '4 2 2', '--a', '--a, --b', 'a', 'a 2',
  'exact', 'economy', 'srgb', 'linearrgb', 'evenodd', 'nonzero', 'optimizespeed', 'optimizequality', 'optimizelegibility', 'geometricprecision', 'crispedges', 'static', 'dynamic', 'non-scaling-stroke',
  'weight', 'style weight', 'weight style', 'emoji', 'text', 'unicode', 'ideograph-alpha', 'space-all', 'trim-start', 'trim-both cap alphabetic', 'cap alphabetic', 'trim-both', 'manual', 'landscape', 'a4', 'root', 'nearest',
  'inset(10%)', 'circle(50%)', 'path("M0 0L10 10")', 'path("M0 0L10 10") 50%', 'light', 'dark', 'standard', 'constrained', 'no-limit', 'allow-keywords', 'numeric-only', 'flex-visual', 'grid-rows', 'drag', 'no-drag', 'move',
  'vertical', 'horizontal', 'vertical-rl', 'sideways-lr', 'space-between', 'spread', 'intersection', 'markers', 'stroke', 'markers fill', 'text-top', 'hanging', 'alphabetic', 'mathematical', 'compact', 'shift', 'under right', 'bar', 'underscore',
  'fit-inline', 'grow', 'shrink', 'clone', 'slice', 'break', 'column-over-row', 'around', 'between', 'flip-block', 'most-height', 'anchors-visible', 'no-overflow', 'break-row', 'page', 'column', 'avoid-page', 'read-only', 'normal normal', '45deg', 'reverse', '--a play', 'content-height', 'a4 landscape',
];

/** 엔진이 읽지만 있어도 화면이 같다고 보는 속성에서 확인할 값 */
export const extra = {
  'caret-color': ['red'], quotes: ['none', '"<" ">"'], 'tab-size': ['4', '20px'], 'user-select': ['none', 'text', 'all'],
  appearance: ['button', 'checkbox', 'listbox', 'menulist', 'menulist-button', 'meter', 'progress-bar', 'push-button', 'radio', 'searchfield', 'slider-horizontal', 'square-button', 'textarea', 'textfield'],
  'text-rendering': ['optimizelegibility', 'geometricprecision', 'optimizespeed'],
  marker: ['url(#m)'], 'marker-start': ['url(#m)'], 'marker-mid': ['url(#m)'], 'marker-end': ['url(#m)'],
};
