import { verifyPixels } from './pixel-hit-browser.mjs';

// 화면으로 넘어가는 html과 body의 overflow도 같은 문서로 확인한다.
const body = ['<body>', '<body style="height:100px;overflow:clip">'];
verifyPixels({
  name: 'document-clip-tiles',
  hitsEnd: 'text',
  states: {
    normal: [],
    body: [body],
    both: [['<html lang="ko">', '<html lang="ko" style="overflow:clip">'], body],
  },
});
