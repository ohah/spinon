import {attributes, createPublisher} from "../../../renderer/src/document.mjs";
import {observeInputProperties} from "../../../../examples/bootstrap/input-properties.fixture.mjs";
import raw from "../../../../spec/internal/evidence/u06-input-properties-2026-12-31/chrome.json" with {type:"text"};

function check(label, value, expected) {
  if (JSON.stringify(value) !== JSON.stringify(expected)) {
    throw Error(label + " " + JSON.stringify(value) + " / " + JSON.stringify(expected));
  }
}

const expected = JSON.parse(raw).observation;
const actual = observeInputProperties();
check("상속", actual.hierarchy, expected.hierarchy);
check("프로퍼티 수", actual.descriptors.length, 29);
check("변환 수", actual.cases.length, 587);
for (const key of ["descriptors", "cases", "shadow", "tags"]) {
  check(key, actual[key].length, expected[key].length);
  expected[key].forEach((row, i) => check(key + " " + i, actual[key][i], row));
}

// 앱과 같은 속성 변환과 차이 계산을 거쳐 같은 입력을 세 번 표시한다.
const publisher = createPublisher(spinon, 0);
const instance = {type:"input", children:[]};
publisher.container.children.push(instance);
function update(props) {
  Object.assign(instance, attributes("input", props));
  publisher.publish();
  publisher.check();
  return document.firstChild;
}
const input = update({name:"query", placeholder:"검색", readOnly:true, type:"TeXt",
  disabled:true, inputMode:"NuMeRiC", enterKeyHint:"DoNe"});
function state(el) {
  return [el.name, el.placeholder, el.readOnly, el.disabled, el.type, el.inputMode, el.enterKeyHint];
}
const first = ["query","검색",true,true,"text","numeric","done"];
check("원본", state(input), first);
check("HTML 입력", input instanceof HTMLInputElement && input instanceof HTMLElement, true);
for (const [key, value] of Object.entries({name:"changed", placeholder:"직접 대입", readOnly:false, disabled:false,
    type:"search", inputMode:"tel", enterKeyHint:"send", minLength:2})) {
  let error;
  try { input[key] = value; } catch (e) { error = e.name; }
  check("직접 쓰기 " + key, error, "InvalidCharacterError");
  check("속성 보존 " + key, state(input), first);
}
check("길이 보존", input.minLength, -1);
const clone = input.cloneNode(false);
check("복제", state(clone), first);
clone.readOnly = false;
clone.inputMode = "tel";
check("복제본 쓰기", [clone.readOnly, clone.inputMode], [false,"tel"]);
check("복제 뒤 원본", state(input), first);

check("객체 유지", input === update({name:"code", placeholder:"숫자", disabled:false, readOnly:false,
  inputmode:"DECIMAL", enterkeyhint:"send"}), true);
check("갱신", state(input), ["code","숫자",false,false,"text","decimal","send"]);
check("기존 객체", input === update({}), true);
check("제거", state(input), ["","",false,false,"text","",""]);
check("문서 반영 횟수", publisher.inspect().commits, 3);
