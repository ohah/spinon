R"SPINONJS(
  // 요소와 시트의 관계는 현재 연결 번호로 확인한다. 분리된 시트도 그때의 규칙은 보존한다.
  const sheetOwners = new WeakMap();
  const styleSheets = new WeakMap();
  const sheetLists = new WeakMap();
  const ruleLists = new WeakMap();
  const ruleData = new WeakMap();
  const styleElements = new WeakSet();

  function checkedStyleElement(element) {
    if (!styleElements.has(element)) throw new TypeError("HTMLStyleElement 객체가 필요합니다");
    return element;
  }

  class HTMLStyleElement extends Element {
    constructor(key, id) {
      super(key, id);
      styleElements.add(this);
    }
    get sheet() { return sheetFor(checkedStyleElement(this)); }
    get disabled() { return sheetFor(checkedStyleElement(this))?.disabled ?? false; }
    set disabled(value) {
      const sheet = sheetFor(checkedStyleElement(this));
      if (sheet) sheet.disabled = value;
    }
  }
  for (const name of ["title", "type", "media"]) {
    Object.defineProperty(HTMLStyleElement.prototype, name, {
      enumerable: true, configurable: true,
      get() { return exactAttributeValue(checkedStyleElement(this), name) ?? ""; },
      set(value) { setAttributeValue(checkedStyleElement(this), name, value); },
    });
  }

  function currentOwner(state) {
    if (state.node) {
      const result = read(query.sheet, nodeId(state.node));
      if (!result.exists || result.text !== state.token) state.node = null;
    }
    return state.node;
  }

  function rememberTitle(node, title) {
    const sheet = styleSheets.get(node);
    if (sheet) {
      const state = sheetOwners.get(sheet);
      if (currentOwner(state)) state.title = title || null;
    }
  }

  class StyleSheet {
    constructor(key = null) {
      if (key !== constructionKey) throw new TypeError("StyleSheet을 직접 만들 수 없습니다");
    }
    get type() { owner(sheetOwners, this); return "text/css"; }
    get href() { owner(sheetOwners, this); return null; }
    get ownerNode() { return currentOwner(owner(sheetOwners, this)); }
    get parentStyleSheet() { owner(sheetOwners, this); return null; }
    get disabled() { return owner(sheetOwners, this).disabled; }
    set disabled(value) {
      const state = owner(sheetOwners, this);
      const disabled = Boolean(value);
      if (disabled !== state.disabled) publishRules(state, state.items, state.edited, disabled);
    }
    get title() {
      const state = owner(sheetOwners, this);
      const node = currentOwner(state);
      if (node) state.title = exactAttributeValue(node, "title") || null;
      return state.title;
    }
  }

  function listForRules(state) {
    if (!state.rules) {
      state.rules = indexed(Object.create(CSSRuleList.prototype),
        () => state.items.length, i => state.items[i] ?? null);
      ruleLists.set(state.rules, state);
    }
    return state.rules;
  }

  function ruleSource(items, replacing, next) {
    return items.map(rule => ruleText(ruleData.get(rule), replacing, next)).join("\n");
  }

  // 문서 변경이 수락된 뒤에만 현재 목록을 바꾼다. 이전 시트는 독립적으로 편집한다.
  function publishRules(state, items, edited, disabled, replacing, next) {
    const css = edited ? ruleSource(items, replacing, next) : "";
    if (css.length + state.token.length > 1048576) fail("QuotaExceededError", "시트 변경이 너무 깁니다");
    const node = currentOwner(state);
    if (state.constructed) {
      updateAdoption(state, css, disabled, state.conditions);
      state.css = css;
    } else if (node) {
      commit([{type: "setSheetRules", node: nodeId(node), token: state.token, css,
        edited: Number(edited), disabled: Number(disabled)}]);
    }
    state.items = items;
    state.edited = edited;
    state.disabled = disabled;
  }

  class CSSStyleSheet extends StyleSheet {
    constructor(options = undefined) {
      super(constructionKey);
      constructSheet(this, options);
    }
    get media() {
      const state = owner(sheetOwners, this);
      return state.constructed ? mediaFor(state, false) : undefined;
    }
    set media(value) {
      const state = owner(sheetOwners, this);
      if (state.constructed) mediaFor(state, false).mediaText = value;
    }
    replaceSync(text) { replaceSheet(this, text, arguments.length, "replaceSync"); }
    async replace(text) {
      replaceSheet(this, text, arguments.length, "replace");
      return this;
    }
    get ownerRule() { owner(sheetOwners, this); return null; }
    get cssRules() { return owner(sheetOwners, this).rules; }
    get rules() { return owner(sheetOwners, this).rules; }
    insertRule(rule, index = 0) {
      const state = owner(sheetOwners, this);
      requireArguments(arguments.length, 1, "insertRule");
      const text = toDOMString(rule).toWellFormed();
      const at = index >>> 0;
      if (at > state.items.length) fail("IndexSizeError", "규칙 삽입 위치가 목록을 넘었습니다");
      const context = state.constructed ? "constructed" : "sheet";
      const added = parsedRule(this, null, ruleSource(state.items), text, context, at);
      const items = state.items.slice();
      items.splice(at, 0, added);
      publishRules(state, items, true, state.disabled);
      return at;
    }
    deleteRule(index) {
      const state = owner(sheetOwners, this);
      requireArguments(arguments.length, 1, "deleteRule");
      const at = index >>> 0;
      if (at >= state.items.length) fail("IndexSizeError", "삭제할 규칙이 없습니다");
      const items = state.items.slice();
      if (ruleData.get(items[at]).type === CSSRule.NAMESPACE_RULE &&
          items.some(rule => ![CSSRule.IMPORT_RULE, CSSRule.NAMESPACE_RULE].includes(ruleData.get(rule).type))) {
        fail("InvalidStateError", "다른 규칙이 참조할 수 있는 이름공간은 먼저 삭제할 수 없습니다");
      }
      const [removed] = items.splice(at, 1);
      const rule = ruleData.get(removed);
      publishRules(state, items, true, state.disabled);
      rule.sheet = null;
    }
  }

  class CSSRule {
    constructor() { throw new TypeError("CSSRule을 직접 만들 수 없습니다"); }
    get type() { return owner(ruleData, this).type; }
    get cssText() { return ruleText(owner(ruleData, this)); }
    get parentStyleSheet() { return ruleRoot(owner(ruleData, this)).sheet; }
    get parentRule() { return owner(ruleData, this).parent; }
  }

  class CSSStyleRule extends CSSRule {
    get cssRules() { return listForRules(styleRuleData(this)); }
    insertRule(rule, index = 0) {
      const data = styleRuleData(this);
      requireArguments(arguments.length, 1, "insertRule");
      return insertChild(this, data, rule, index);
    }
    deleteRule(index) {
      const data = styleRuleData(this);
      requireArguments(arguments.length, 1, "deleteRule");
      deleteChild(data, index >>> 0);
    }
    get selectorText() { return styleRuleData(this).header; }
    set selectorText(value) {
      const rule = styleRuleData(this);
      replaceSelector(rule, toDOMString(value).toWellFormed());
    }
    get style() { return ruleStyleFor(this); }
    set style(value) { ruleStyleFor(this).cssText = value; }
  }

)SPINONJS"
#include "spinon_dom_nested_rules.inc"
#include "spinon_dom_media.inc"
#include "spinon_dom_constructed.inc"
R"SPINONJS(
  for (const [name, value] of Object.entries({STYLE_RULE: 1, IMPORT_RULE: 3, MEDIA_RULE: 4,
      FONT_FACE_RULE: 5, PAGE_RULE: 6, KEYFRAMES_RULE: 7, KEYFRAME_RULE: 8, MARGIN_RULE: 9,
      NAMESPACE_RULE: 10, COUNTER_STYLE_RULE: 11, SUPPORTS_RULE: 12, FONT_FEATURE_VALUES_RULE: 14})) {
    for (const target of [CSSRule, CSSRule.prototype]) {
      Object.defineProperty(target, name, {value, enumerable: true});
    }
  }

  class CSSRuleList {
    constructor() { throw new TypeError("CSSRuleList를 직접 만들 수 없습니다"); }
    get length() { return owner(ruleLists, this).items.length; }
    item(index) {
      const state = owner(ruleLists, this);
      requireArguments(arguments.length, 1, "item");
      const at = index >>> 0;
      return state.items[at] ?? null;
    }
  }

  function sheetFor(node) {
    const id = nodeId(node);
    const key = read(query.sheet, id);
    if (!key.exists) return null;
    const previous = styleSheets.get(node);
    if (previous && sheetOwners.get(previous).token === key.text) return previous;
    const sheet = Object.create(CSSStyleSheet.prototype);
    const data = read(query.sheet, id, 2);
    const state = {node, token: key.text, title: exactAttributeValue(node, "title") || null,
      disabled: Boolean(data.value & 1), edited: Boolean(data.value & 2),
      items: readRuleTree(sheet, null, JSON.parse(data.text))};
    listForRules(state);
    sheetOwners.set(sheet, state);
    styleSheets.set(node, sheet);
    return sheet;
  }

  function sheetIds() { return JSON.parse(read(query.sheet, 0).text); }
  function sheetAt(index) {
    const id = sheetIds()[index];
    return id === undefined ? null : sheetFor(wrap(id));
  }
  class StyleSheetList {
    constructor() { throw new TypeError("StyleSheetList를 직접 만들 수 없습니다"); }
    get length() { owner(sheetLists, this); return sheetIds().length; }
    item(index) {
      owner(sheetLists, this);
      requireArguments(arguments.length, 1, "item");
      return sheetAt(index >>> 0);
    }
  }
  const documentSheets = indexed(Object.create(StyleSheetList.prototype), () => sheetIds().length, sheetAt);
  sheetLists.set(documentSheets, true);
  Object.defineProperty(Document.prototype, "styleSheets", {
    enumerable: true, configurable: true,
    get() {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      return documentSheets;
    },
  });
  for (const ctor of [StyleSheetList, CSSRuleList, MediaList]) {
    Object.defineProperty(ctor.prototype, Symbol.iterator, {
      value: Array.prototype.values, configurable: true, writable: true,
    });
  }
  for (const ctor of [HTMLStyleElement, StyleSheet, CSSStyleSheet, CSSRuleList, StyleSheetList, MediaList,
      CSSGroupingRule, CSSConditionRule, ...ruleClasses.values()]) {
    for (const key of Object.getOwnPropertyNames(ctor.prototype)) {
      if (key !== "constructor" && Object.getOwnPropertyDescriptor(ctor.prototype,key).configurable)
        Object.defineProperty(ctor.prototype, key, {enumerable: true});
    }
    Object.defineProperty(ctor.prototype, Symbol.toStringTag, {value: ctor.name, configurable: true});
    Object.defineProperty(globalThis, ctor.name, {value: ctor, writable: true, configurable: true});
  }
)SPINONJS"
