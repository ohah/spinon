import {createElement as h} from "react";
import {createDocumentRoot} from "../../../react/src/document.mjs";
import {observeScriptClicks,observeClickTrees} from "../../../../examples/bootstrap/script-click.fixture.mjs";
import raw from "../../../../spec/internal/evidence/j12-script-click-2026-12-31/chrome.json" with {type:"text"};

function check(actual,expected,label) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw Error(label + " " + JSON.stringify(actual) + " / " + JSON.stringify(expected));
  }
}
const expected = JSON.parse(raw);
const actual = {...observeScriptClicks(),...observeClickTrees()};
check(actual.events.length,9,"요소");
check(actual.groups.length,12,"비활성 요소");
for (const key of ["events","elements","recursion","invalid","descriptor","shadow","groups","moving","propagation"]) {
  check(actual[key].length,expected[key].length,key);
  expected[key].forEach((row,i)=>check(actual[key][i],row,key + " " + i));
}

// 같은 세션의 React 문서에서 직접 DOM 전파와 호스트가 승인한 경로를 구분한다.
const root = createDocumentRoot(spinon);
let app = 0;
const click = ()=>app++;
function render(disabled) {
  root.render(h("div",null,h("button",{disabled,onClick:click},"실행"),
    h("a",{href:"/help",onClick:click},"안내")));
}
render(false);
const button = document.firstChild.firstChild;
const a = button.nextSibling;
const log = [];
let last;
document.addEventListener("click",e=>{
  e.preventDefault();
  log.push([e.target.localName,e.isTrusted,e.eventPhase,e.composedPath().length]);
  last = e;
});
button.click();
a.click();
render(true);
check(document.firstChild.firstChild === button,true,"버튼 유지");
button.click();
render(false);
button.click();
check(log,[["button",false,3,4],["a",false,3,4],["button",false,3,4]],"앱 문서의 DOM 클릭");
check([app,last.defaultPrevented,last.currentTarget,last.composedPath().length],[0,true,null,0],"앱 처리기와 경로");
check(root.inspect().targets.length,2,"앱 처리기 등록");
root.unmount();
button.click();
check([app,log.length],[0,3],"분리한 노드");
