import { generator } from './flex-tree-samples.mjs';

// 낱말의 경계와 대소문자가 까다로운 글. 여러 언어의 글자와 부호, 숫자를 섞는다.
const words = ['hello', 'World', 'iPhone', "don't", 'o’neill', 'well-known', '3rd', '2nd-hand', 'a.b', 'a:b', 'a,b', 'a_b', '(foo)', '“quoted”', "'tis", '«élan»', '¿qué?', '@user', '#tag', '$cash',
  'ßeta', 'straße', 'éclair', 'e\u0301lan', 'ǆungla', 'ﬁnd', 'ŉa', 'ΟΔΥΣΣΕΥΣ', 'ΌΣΟΣ', 'ᾳδης', 'москва', 'İstanbul', 'ısı', 'ქართული', 'հայ', '가나다', '한글abc', 'abc한글', '日本語', 'ひらがなabc', 'x²', '½cup', 'Ⅳth', 'ⓐb', '𐐨𐐩',
  'e-mail', 'rock&roll', 'and/or', 'c++', '50%off', 'v1.2b', 'mc\u00a0donald', 'soft\u00adhyphen', 'zero\u200bwidth', '👍good', '…wait', 'ʻokina', 'ʰa', 'ªb', '_init', '__a_b', '·dot', 'ㅋㅋabc', '한3a', "한'a", 'ʻʻab', '€uro', '\u200dab', '*note', '~a', '^a', '一a', 'ーa', 'กข', 'กa', '１ａ', 'ａｂ', 'ꙁa'];
const modes = ['uppercase', 'lowercase', 'capitalize', 'none'];

/** 요소가 낱말의 가운데를 나누거나 겹치면서 저마다 다른 변환을 쓰는 문단 */
export function transformParagraphs() {
  const next = generator(20271224);
  const pick = values => values[Math.floor(next() * values.length)];
  const text = depth => Array.from({ length: 1 + Math.floor(next() * 4) }, () => {
    const word = pick(words);
    if (depth > 2 || next() > 0.4) return word;
    const inner = next() < 0.5 ? word : text(depth + 1);
    const span = '<span' + (next() < 0.7 ? ' style="text-transform:' + pick(modes) + '"' : '') + '>' + inner + '</span>';
    // 앞뒤의 글자에 붙은 요소는 낱말을 나누지 않는다.
    return next() < 0.4 ? pick(['a', 'x', 'é', "'", '-', ' ', '_', '한', '.', '3', 'e\u0301', '１', '²', 'ʰ', 'ก', 'ⓐ', '\u00a0', '日', '👍']) + span + pick(['b', 'z', 's', '’s', ' ']) : span;
  }).join(next() < 0.85 ? ' ' : pick(['', '<br>', ' \n ']));
  const single = modes.slice(0, 3).flatMap(mode => words.map(word => '<p style="text-transform:' + mode + '">' + word + '</p>'));
  return [...single, ...Array.from({ length: 600 }, () => '<p style="text-transform:' + pick(modes) + '">' + text(0) + '</p>')];
}
