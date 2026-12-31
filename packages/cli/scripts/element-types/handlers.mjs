import {createElement as h} from "react";
import {createDocumentRoot} from "../../../react/src/document.mjs";
import {observeEventHandlers,observeHandlerOrder} from "../../../../examples/bootstrap/event-handlers.fixture.mjs";
import raw from "../../../../spec/internal/evidence/j12-event-handlers-2026-12-31/chrome.json" with {type:"text"};

function check(actual,expected,label) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw Error(label + " " + JSON.stringify(actual) + " / " + JSON.stringify(expected));
  }
}
const expected = JSON.parse(raw);
const actual = {...observeEventHandlers(),...observeHandlerOrder()};
check(actual.fields.length,321,"대상별 처리기");
for (const key of ["fields","receivers","values","order","cancelled","nested","changes","clicks"]) {
  check(actual[key].length,expected[key].length,key);
  expected[key].forEach((row,i)=>check(actual[key][i],row,key + " " + i));
}

// 렌더러의 앱 콜백을 호출하지 않고 DOM 처리기만 실행한다.
const root = createDocumentRoot(spinon);
let app = 0;
const click = ()=>app++;
function render(disabled) {
  root.render(h("div",null,h("button",{disabled,onClick:click},"실행"),h("input",{required:true})));
}
render(false);
const button = document.firstChild.firstChild;
const field = button.nextSibling;
const log = [];
button.onclick = function(e) {
  log.push([this===button,e.target===button,e.isTrusted,e.eventPhase]);
  return false;
};
document.onclick = function(e) { log.push([this===document,e.defaultPrevented,e.eventPhase]); };
globalThis.onclick = function(e) { log.push([this===globalThis,e.defaultPrevented,e.eventPhase]); };
button.click();
render(true);
check(document.firstChild.firstChild === button,true,"버튼 유지");
button.click();
render(false);
button.click();
const one = [[true,true,false,2],[true,true,3],[true,true,3]];
check(log,[...one,...one],"클릭 전파");
check([app,root.inspect().targets.length],[0,1],"앱 콜백");
const copy = button.cloneNode(true);
check(copy.onclick,null,"복제한 요소");
copy.click();
check(log.length,6,"복제한 요소의 클릭");
let invalid;
field.oninvalid = e=>{ invalid=e; return false; };
document.oninvalid = ()=>log.push("버블");
check(field.checkValidity(),false,"입력 검사");
check([invalid.target===field,invalid.isTrusted,invalid.bubbles,invalid.defaultPrevented],
  [true,true,false,true],"입력 오류");
root.unmount();
button.click();
check(log,[...one,...one,one[0]],"분리 후 대상 처리기");
check(app,0,"분리 후 앱 콜백");
