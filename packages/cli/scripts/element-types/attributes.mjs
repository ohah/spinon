import {attributes,createPublisher} from "../../../renderer/src/document.mjs";
import {observeHtmlAttributes} from "../../../../examples/bootstrap/html-attributes.fixture.mjs";
import raw from "../../../../spec/internal/evidence/r01-html-attributes-2026-12-31/chrome.json" with {type:"text"};

function check(actual,expected,label) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw Error(label + " " + JSON.stringify(actual) + " / " + JSON.stringify(expected));
  }
}
const expected = JSON.parse(raw);
const actual = observeHtmlAttributes();
check(actual.descriptors.length,41,"프로퍼티");
check(actual.cases.length,788,"변환");
for (const key of ["descriptors","cases","copies","shadow","buttons"]) {
  check(actual[key].length,expected[key].length,key);
  expected[key].forEach((row,i)=>check(actual[key][i],row,key + " " + i));
}

// 렌더러가 소유한 노드의 변경과 앱이 만든 사본의 변경을 분리한다.
const publisher = createPublisher(spinon,0);
const instance = {type:"button",children:[]};
publisher.container.children.push(instance);
function update(props) {
  Object.assign(instance,attributes("button",props));
  publisher.publish();
  publisher.check();
  return document.firstChild;
}
function inspect(button) {
  return [button.name,button.disabled,button.value,button.type,button.getAttribute("disabled")];
}
const button = update({name:"저장",disabled:true});
const initial = ["저장",true,"","submit",""];
check(inspect(button),initial,"비활성 버튼");
for (const [key,value] of Object.entries({name:"다른 이름",disabled:false,type:"reset",value:"변경"})) {
  let error;
  try { button[key] = value; } catch (e) { error = e.name; }
  check(error,"InvalidCharacterError","직접 쓰기 " + key);
  check(inspect(button),initial,"속성 보존");
}
const copy = button.cloneNode(false);
check(inspect(copy),initial,"복제");
copy.disabled = false;
copy.name = "사본";
copy.value = "값";
copy.type = "RESET";
check(inspect(copy),["사본",false,"값","reset",null],"사본 변경");
check(inspect(button),initial,"원본 유지");
check(update({name:"전송",disabled:false}) === button,true,"버튼 유지");
check(inspect(button),["전송",false,"","submit",null],"갱신");
check(update({}) === button,true,"제거 뒤 참조");
check(inspect(button),["",false,"","submit",null],"제거");
check(publisher.inspect().commits,3,"제출 횟수");
