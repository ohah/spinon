import { createElement as h } from 'react';

const valid = (value, limit) => typeof value === 'string' && value.length <= limit &&
  value.trim().length && !/[\0-\x08\x0b-\x1f\x7f\ud800-\udfff]/u.test(value);
const escape = value => value.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');

// 텍스트 위치에만 두 문자열을 넣는다. 브라우저는 별도의 권한 없는 프레임을 쓴다.
export function LocalWebView({ title, text, height = 144, ...other }) {
  if (Object.keys(other).length || !valid(title, 96) || !valid(text, 4096)) {
    throw new TypeError('LocalWebView에는 제목과 본문 문자열, 선택적인 높이만 지정하세요');
  }
  if (!Number.isInteger(height) || height < 96 || height > 1024) {
    throw new RangeError('LocalWebView 높이는 96~1024 사이의 정수여야 합니다');
  }
  if (typeof window === 'undefined') {
    return h('div', { 'data-spinon-local-page': JSON.stringify([title, text]), style: { height } });
  }
  const srcDoc = '<!doctype html><html lang="ko"><meta charset="utf-8">' +
    '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; style-src \'unsafe-inline\'">' +
    '<style>body{margin:12px;background:#e0f2fe;color:#102030;font:16px/24px sans-serif;' +
    'white-space:pre-wrap;overflow-wrap:anywhere;overflow:hidden}h1{font:bold 20px/28px sans-serif;margin:0 0 8px}</style>' +
    '<h1>' + escape(title) + '</h1>' + escape(text) + '</html>';
  return h('iframe', { title, srcDoc, sandbox: '', tabIndex: -1,
    style: { display: 'block', border: 0, width: '100%', height, pointerEvents: 'none' } });
}
