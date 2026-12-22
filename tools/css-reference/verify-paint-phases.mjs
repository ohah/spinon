import { verifyPixels } from './pixel-hit-browser.mjs';

// `changed`는 모바일 앱에서 실행하는 paint-phases-update.js의 결과와 같은 문서다.
verifyPixels({
  name: 'paint-phases',
  hitsEnd: 'app',
  update: true,
  states: {
    initial: [],
    changed: [['style="display:block"><div', 'style="display:flex"><div']],
  },
});
