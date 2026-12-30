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
    constructor() { throw new TypeError("StyleSheet을 직접 만들 수 없습니다"); }
    get type() { owner(sheetOwners, this); return "text/css"; }
    get href() { owner(sheetOwners, this); return null; }
    get ownerNode() { return currentOwner(owner(sheetOwners, this)); }
    get parentStyleSheet() { owner(sheetOwners, this); return null; }
    get disabled() { owner(sheetOwners, this); return false; }
    get title() {
      const state = owner(sheetOwners, this);
      const node = currentOwner(state);
      if (node) state.title = exactAttributeValue(node, "title") || null;
      return state.title;
    }
  }

  class CSSStyleSheet extends StyleSheet {
    get ownerRule() { owner(sheetOwners, this); return null; }
    get cssRules() { return owner(sheetOwners, this).rules; }
    get rules() { return owner(sheetOwners, this).rules; }
  }

  class CSSRule {
    constructor() { throw new TypeError("CSSRule을 직접 만들 수 없습니다"); }
    get type() { return owner(ruleData, this).type; }
    get cssText() { return owner(ruleData, this).text; }
    get parentStyleSheet() { return owner(ruleData, this).sheet; }
    get parentRule() { owner(ruleData, this); return null; }
  }

  class CSSStyleRule extends CSSRule {
    get selectorText() {
      const rule = owner(ruleData, this);
      if (rule.selector === null) throw new TypeError("CSSStyleRule 객체가 필요합니다");
      return rule.selector;
    }
  }

  for (const [name, value] of Object.entries({STYLE_RULE: 1, IMPORT_RULE: 3, MEDIA_RULE: 4,
      FONT_FACE_RULE: 5, PAGE_RULE: 6, KEYFRAMES_RULE: 7, KEYFRAME_RULE: 8, MARGIN_RULE: 9,
      NAMESPACE_RULE: 10, COUNTER_STYLE_RULE: 11, SUPPORTS_RULE: 12, FONT_FEATURE_VALUES_RULE: 14})) {
    for (const target of [CSSRule, CSSRule.prototype]) {
      Object.defineProperty(target, name, {value, enumerable: true});
    }
  }

  class CSSRuleList {
    constructor() { throw new TypeError("CSSRuleList를 직접 만들 수 없습니다"); }
    get length() { return owner(ruleLists, this).length; }
    item(index) {
      const items = owner(ruleLists, this);
      requireArguments(arguments.length, 1, "item");
      return items[index >>> 0] ?? null;
    }
  }

  function sheetFor(node) {
    const id = nodeId(node);
    const key = read(query.sheet, id);
    if (!key.exists) return null;
    const previous = styleSheets.get(node);
    if (previous && sheetOwners.get(previous).token === key.text) return previous;
    const sheet = Object.create(CSSStyleSheet.prototype);
    const rows = JSON.parse(read(query.sheet, id, 1).text);
    const items = rows.map(([type, text, selector]) => {
      const rule = Object.create(selector === null ? CSSRule.prototype : CSSStyleRule.prototype);
      ruleData.set(rule, {sheet, type, text, selector});
      return rule;
    });
    const rules = indexed(Object.create(CSSRuleList.prototype), () => items.length, i => items[i] ?? null);
    ruleLists.set(rules, items);
    sheetOwners.set(sheet, {node, token: key.text, title: exactAttributeValue(node, "title") || null, rules});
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
  for (const ctor of [StyleSheetList, CSSRuleList]) {
    Object.defineProperty(ctor.prototype, Symbol.iterator, {
      value: Array.prototype.values, configurable: true, writable: true,
    });
  }
  for (const ctor of [HTMLStyleElement, StyleSheet, CSSStyleSheet, CSSRule, CSSStyleRule, CSSRuleList, StyleSheetList]) {
    for (const key of Object.getOwnPropertyNames(ctor.prototype)) {
      if (key !== "constructor" && Object.getOwnPropertyDescriptor(ctor.prototype,key).configurable)
        Object.defineProperty(ctor.prototype, key, {enumerable: true});
    }
    Object.defineProperty(ctor.prototype, Symbol.toStringTag, {value: ctor.name, configurable: true});
    Object.defineProperty(globalThis, ctor.name, {value: ctor, writable: true, configurable: true});
  }
)SPINONJS"
