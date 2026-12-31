import {attributes,createPublisher} from "../../../renderer/src/document.mjs";
import {observeLinkRelations,observeLinkText} from "../../../../examples/bootstrap/link-relations.fixture.mjs";
import raw from "../../../../spec/internal/evidence/r01-link-relations-2026-12-31/chrome.json" with {type:"text"};

function check(actual,expected,label) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw Error(label + " " + JSON.stringify(actual) + " / " + JSON.stringify(expected));
  }
}
const expected = JSON.parse(raw);
const actual = {...observeLinkRelations(),text:observeLinkText()};
check(actual.text.length,18,"본문");
check(actual.supported.length,72,"관계 이름");
for (const key of ["descriptors","mutations","supported","failures","clone","shadow","forward","text"]) {
  check(actual[key].length,expected[key].length,key);
  expected[key].forEach((row,i)=>check(actual[key][i],row,key + " " + i));
}

const publisher = createPublisher(spinon,0);
const label = {type:"#text",text:"안내",children:[]};
const anchor = {type:"a",children:[label]};
publisher.container.children.push(anchor);
function update(rel,text) {
  Object.assign(anchor,attributes("a",{href:"/help",rel,className:"메뉴"}));
  label.text = text;
  publisher.publish();
  publisher.check();
}
update("  opener  opener ","안내");
const a = document.firstChild, tokens = a.relList, classes = a.classList;
const state = () => [a.rel,tokens.value,[...tokens],a.text,classes.value,a.href];
const original = ["  opener  opener ","  opener  opener ",["opener"],"안내","메뉴","/help"];
check(state(),original,"처음");
for (const [change,expected] of [
  [()=>tokens.add("noopener"),"InvalidCharacterError"],
  [()=>{a.relList = "다른 값";},"InvalidCharacterError"],
  [()=>{a.text = "접근";},"InvalidStateError"],
]) {
  let error;
  try { change(); } catch (e) { error = e.name; }
  check(error,expected,"소유권 거부");
  check(state(),original,"거부 후 원본");
}
const copy = a.cloneNode(true);
copy.text = "사본";
copy.relList.toggle("opener");
check([copy.text,copy.rel,copy.className],["사본","","메뉴"],"복제");
check(state(),original,"원본 보존");
update("noreferrer 도움","변경");
check(state(),["noreferrer 도움","noreferrer 도움",["noreferrer","도움"],"변경","메뉴","/help"],"변경");
update(null,"끝");
check(state(),["","",[],"끝","메뉴","/help"],"제거");
check(a.getAttribute("rel"),null,"속성 없음");
check(a === document.firstChild && a.relList === tokens && a.classList === classes,true,"참조 유지");
check(publisher.inspect().commits,3,"제출 횟수");
