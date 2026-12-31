import {attributes,createPublisher} from "../../../renderer/src/document.mjs";
import {observeLinkAddresses} from "../../../../examples/bootstrap/link-address.fixture.mjs";
import raw from "../../../../spec/internal/evidence/r01-link-address-2026-12-31/chrome.json" with {type:"text"};

function check(actual,expected,label) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw Error(label + " " + JSON.stringify(actual) + " / " + JSON.stringify(expected));
  }
}
const expected = JSON.parse(raw);
const actual = observeLinkAddresses();
check(actual.addresses.length,34,"주소");
check(actual.changes.length,132,"부분 변경");
for (const key of ["descriptors","addresses","changes","errors","shadow"]) {
  check(actual[key].length,expected[key].length,key);
  expected[key].forEach((row,i)=>check(actual[key][i],row,key + " " + i));
}

// 같은 노드를 갱신하면서 원문과 직렬화 결과를 함께 읽는다.
const publisher = createPublisher(spinon,0);
const anchor = {type:"a",children:[]}, image = {type:"img",children:[]};
const root = {type:"div",children:[anchor,image],...attributes("div",{})};
publisher.container.children.push(root);
function update(href,src) {
  Object.assign(anchor,attributes("a",{href}));
  Object.assign(image,attributes("img",{src}));
  publisher.publish();
  publisher.check();
}
function inspect(a,img) {
  return [a.getAttribute("href"),a.href,String(a),a.hostname,img.getAttribute("src"),img.src];
}
update("https://A.test:443/x"," asset.png ");
const a = document.firstChild.firstChild, img = a.nextSibling;
const first = ["https://A.test:443/x","https://a.test/x","https://a.test/x","a.test"," asset.png ","asset.png"];
check(inspect(a,img),first,"주소 원문");
for (const [node,key] of [[a,"href"],[a,"hash"],[img,"src"]]) {
  let error;
  try { node[key] = "changed"; } catch (e) { error = e.name; }
  check(error,"InvalidCharacterError","직접 쓰기 " + key);
  check(inspect(a,img),first,"원본 보존");
}
const link = a.cloneNode(false), icon = img.cloneNode(false);
link.hash = "새";
icon.src = "/new";
check([link.href,icon.src],["https://a.test/x#%EC%83%88","/new"],"독립된 사본");
check(inspect(a,img),first,"원본 유지");
update("/entry/12","images/photo.png");
check(inspect(a,img),["/entry/12","/entry/12","/entry/12","","images/photo.png","images/photo.png"],"갱신");
update();
check(inspect(a,img),[null,"","","",null,""],"제거");
check(document.firstChild.firstChild === a && a.nextSibling === img,true,"객체 유지");
check(publisher.inspect().commits,3,"제출 횟수");
const url = new URL("../next?key=a","https://a.test/view/");
url.searchParams.set("key","한 글");
check(url.href,"https://a.test/next?key=%ED%95%9C+%EA%B8%80","기존 주소 변환");
