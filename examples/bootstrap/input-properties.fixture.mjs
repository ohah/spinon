// 브라우저와 모바일에서 같은 함수를 실행한다. 대입 뒤의 읽기와 실제 속성을 따로 기록한다.
export function observeInputProperties() {
  const create = tag => document.createElement(tag);
  const input = create("input"), div = create("div");
  const common = ["title", "lang", "accessKey", "dir", "inputMode", "enterKeyHint", "autofocus"];
  const strings = ["name", "placeholder", "accept", "alt", "dirName", "pattern", "min", "max", "step", "formTarget"];
  const flags = ["readOnly", "disabled", "required", "multiple", "formNoValidate", "defaultChecked"];
  const numbers = ["minLength", "maxLength", "size"];
  const kinds = ["type", "formMethod", "formEnctype"];
  const attributes = {defaultChecked: "checked"};
  const descriptor = (element, key) => Object.getOwnPropertyDescriptor(element, key);
  function status(call) {
    try { call(); return "ok"; }
    catch (e) { return e.name; }
  }
  const hierarchy = [
    Object.getPrototypeOf(HTMLElement.prototype) === Element.prototype,
    Object.getPrototypeOf(HTMLInputElement.prototype) === HTMLElement.prototype,
    status(() => new HTMLElement()), status(() => new HTMLInputElement()),
    ...["div", "input", "img", "style"].map(tag => create(tag) instanceof HTMLElement),
    Object.prototype.toString.call(input),
  ];
  const descriptors = [], cases = [];
  const current = (field, key) => [field[key], field.getAttribute(attributes[key] ?? key.toLowerCase())];
  const failure = {toString() { throw new RangeError(); }};
  for (const key of [...common, ...strings, ...flags, ...numbers, ...kinds]) {
    const shared = common.includes(key);
    const el = create("input"), wrong = shared ? {} : div;
    const desc = descriptor(shared ? HTMLElement.prototype : HTMLInputElement.prototype, key);
    const {get, set} = desc;
    let converted = false;
    const arg = {toString() { converted = true; return "2"; }};
    descriptors.push([key, get.name, set.name, get.length, set.length, desc.enumerable, desc.configurable,
      status(() => get.call(wrong)), status(() => set.call(wrong, arg)), converted,
      status(() => set.call(create("input"))), Object.hasOwn(input, key)]);
    const name = attributes[key] ?? key.toLowerCase();
    function row(label, change) {
      cases.push([key, label, status(change), ...current(el, key)]);
    }
    row("initial", () => {});
    row("no-argument", () => set.call(el));
    row("raw", () => el.setAttribute(name, "FaLsE"));
    row("remove", () => el.removeAttribute(name));
    if (numbers.includes(key)) {
      for (const s of ["", "0", "00012", " \t+19px", "3.5", "1e2", "-0", "-1", "+ 2", "\u00a03",
                       "2147483647", "2147483648", "4294967295", "4294967296", "999999999999999999999"]) {
        row("attr:" + s, () => el.setAttribute(name, s));
      }
      for (const value of [5, 0, -1, -2.2, 1.9, " +9 ", 2147483647, 2147483648, 4294967295,
                           4294967296, 4294967298, null, undefined, NaN, Infinity, 2n, Symbol()]) {
        row("set:" + typeof value + ":" + String(value), () => { el[key] = value; });
      }
      row("convert", () => { el[key] = {valueOf() { el.setAttribute(name, "10"); return 6; }}; });
    } else if (key === "autofocus" || flags.includes(key)) {
      for (const [i, value] of [true, false, "false", "", 3, 0, {}, null, undefined, Symbol(), 0n, failure].entries()) {
        row("flag:" + i, () => { el[key] = value; });
      }
    } else {
      const words = {
        type: ["TeXt", "SEARCH", "tel", "Url", "email", "password", "date", "month", "week", "time",
               "datetime-local", "datetime", "number", "range", "color", "checkbox", "radio", "file",
               "submit", "image", "reset", "button", "hidden", " search ", "ſearch"],
        inputMode: ["TeXT", "NUMERIC", "decimal", "tel", "email", "url", "search", "None", " numeric ", "numerİc"],
        enterKeyHint: ["EnTeR", "Done", "go", "next", "previous", "search", "send", "go "],
        formMethod: ["PoSt", "get", "dialog", "PATCH"],
        formEnctype: ["text/plain", "MULTIPART/FORM-DATA", "application/x-www-form-urlencoded", "text/html"],
        dir: ["AuTo", "LTR", "rtl", " rtl"],
      };
      for (const s of words[key] ?? ["한글💙", "a\r\nb", "\ud800", "앞\u0000뒤"]) {
        row("word:" + s, () => { el[key] = s; });
      }
      for (const [i, value] of ["", null, undefined, 42, false, Symbol(), failure].entries()) {
        row("value:" + i, () => { el[key] = value; });
      }
      row("convert", () => { el[key] = {toString() { el.setAttribute(name, "before"); return "X"; }}; });
    }
    row("last", () => el.removeAttribute(name));
    if (Object.hasOwn(el, key)) throw Error(key + " 프로퍼티가 객체에 남았습니다");
  }
  const hidden = create("input");
  const get = hidden.getAttribute.bind(hidden);
  const trap = () => { throw Error("가려진 공개 메서드"); };
  hidden.getAttribute = hidden.setAttribute = hidden.removeAttribute = hidden.hasAttribute = trap;
  hidden.readOnly = true;
  hidden.placeholder = "검색";
  const shadow = [hidden.readOnly, hidden.placeholder, get("readonly"), get("placeholder")];
  hidden.readOnly = false;
  shadow.push(hidden.readOnly, get("readonly"));
  const tags = ["div","input","img","style"].map(tag => {
    const node = create(tag);
    node.title = "안내";
    node.inputMode = "NuMeRiC";
    node.enterKeyHint = "DoNe";
    return [tag, node.title, ...current(node, "inputMode"), ...current(node, "enterKeyHint")];
  });
  return {hierarchy, descriptors, cases, shadow, tags};
}
