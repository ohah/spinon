import assert from 'node:assert/strict';

const content='<span id="badge">A</span><span id="row">B</span><span id="cell">C</span>';
const target='<div id="box" class="start">'+content+'</div><div id="hidden"></div><div id="empty"></div>';
export const displayMarkup='<main id="app"><div class="page">'+target+'</div></main>';
export function displayTemplate(raw){
  const box='<div id="box" className={next?\'next\':\'start\'}>';
  assert.ok(raw.includes(box+'</div>'));
  return raw.replace(box,box+content);
}
