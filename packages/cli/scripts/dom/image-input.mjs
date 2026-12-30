import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

function source(name) {
  const url=new URL('../../../../tests/fixtures/resources/'+name+'.png',import.meta.url);
  return 'data:image/png;base64,'+readFileSync(url).toString('base64');
}
const first=source('c14-1-png-basic');
const other=source('c11-4-overflow-auto-minimum-10x10');
const common='id="box" width="72" height="30"';
export const imageMarkup='<main id="app"><div class="page"><img '+common+' class="start" alt="첫 그림" src="'+first+'"></div></main>';
export const changeImage='next=>{const img=document.getElementById("box");img.className=next?"next":"start";img.alt=next?"둘째 그림":"첫 그림";img.src=next?"'+other+'":"'+first+'";}';
export function imageTemplate(raw){
  const start=raw.indexOf('<div id="box"'),end=raw.indexOf('<p>문서 확인');
  assert.ok(start>=0&&end>start);
  return raw.slice(0,start)+'<img '+common+' className={next?"next":"start"} alt={next?"둘째 그림":"첫 그림"} src={next?"'+other+'":"'+first+'"} />\n    '+raw.slice(end);
}
