R"SPINONJS(
  class CSSGroupingRule extends CSSRule {
    get cssRules() { return listForRules(groupData(this)); }
    insertRule(rule, index = 0) {
      const data = groupData(this);
      requireArguments(arguments.length, 1, "insertRule");
      return insertChild(this, data, rule, index);
    }
    deleteRule(index) {
      const data = groupData(this);
      requireArguments(arguments.length, 1, "deleteRule");
      deleteChild(data, index >>> 0);
    }
  }

  class CSSConditionRule extends CSSGroupingRule {
    get conditionText() { return groupData(this, "media", "supports", "container").header; }
  }
  class CSSMediaRule extends CSSConditionRule {
    get media() { return mediaFor(groupData(this, "media"), true); }
    set media(value) { mediaFor(groupData(this, "media"), true).mediaText = value; }
  }
  class CSSSupportsRule extends CSSConditionRule {}
  class CSSContainerRule extends CSSConditionRule {
    get containerName() {
      const {fields} = groupData(this, "container");
      return fields.length === 1 ? fields[0][0] : "";
    }
    get containerQuery() {
      const {fields} = groupData(this, "container");
      return fields.length === 1 ? fields[0][2] : "";
    }
    get conditions() {
      const data = groupData(this, "container");
      // 항목 편집은 목록에만 남고 규칙 직렬화와 화면 계산에는 전달되지 않는다.
      return data.conditions ??= Object.freeze(data.fields.map(([, name, query]) => ({name, query})));
    }
  }
  class CSSStartingStyleRule extends CSSGroupingRule {}
  class CSSScopeRule extends CSSGroupingRule {
    get start() { return groupData(this, "scope").fields[0]; }
    get end() { return groupData(this, "scope").fields[1]; }
  }
  class CSSLayerBlockRule extends CSSGroupingRule {
    get name() { return groupData(this, "layer").header; }
  }
  class CSSNestedDeclarations extends CSSRule {
    get style() { return ruleStyleFor(this, "declarations"); }
    set style(value) { ruleStyleFor(this, "declarations").cssText = value; }
  }

  const ruleClasses = new Map([
    ["style", CSSStyleRule], ["media", CSSMediaRule], ["supports", CSSSupportsRule],
    ["container", CSSContainerRule], ["starting-style", CSSStartingStyleRule],
    ["scope", CSSScopeRule], ["layer", CSSLayerBlockRule], ["declarations", CSSNestedDeclarations],
    ["other", CSSRule],
  ]);
  function groupData(object, ...allowed) {
    const data = owner(ruleData, object);
    if (!data.items || data.family === "style" || (allowed.length && !allowed.includes(data.family))) {
      throw new TypeError("해당 그룹 규칙 객체가 필요합니다");
    }
    return data;
  }

  // 얕은 행 목록에서 객체를 한 번씩 만든다. 시트 참조는 루트 규칙에만 둔다.
  function readRuleTree(sheet, parent, rows) {
    const roots = [], ancestors = [];
    for (const [depth, type, family, header, source, fields] of rows) {
      const object = Object.create(ruleClasses.get(family).prototype);
      const container = depth ? ancestors[depth - 1] : parent;
      const items = family === "other" || family === "declarations" ? null : [];
      ruleData.set(object, {type, family, header, source, items, fields, conditions: null, parent: container, sheet: container ? null : sheet});
      if (depth) ruleData.get(container).items.push(object);
      else roots.push(object);
      ancestors.length = depth;
      ancestors.push(object);
    }
    return roots;
  }

  function ruleRoot(rule) {
    while (rule.parent) rule = ruleData.get(rule.parent);
    return rule;
  }
  function childContext(rule) {
    while (rule) {
      if (rule.family === "style" || rule.family === "scope") return rule.family;
      rule = ruleData.get(rule.parent);
    }
    return "group";
  }

  // 호출 스택에 의존하지 않고 현재 트리 또는 변경 후보의 표기를 만든다.
  function ruleText(root, replacing, next) {
    const chunks = [], pending = [root];
    while (pending.length) {
      const part = pending.pop();
      if (typeof part === "string") {
        chunks.push(part);
        continue;
      }
      const rule = part === replacing ? next : part;
      const {family, header, source, items} = rule;
      if (family === "other" || family === "declarations") {
        chunks.push(family === "other" ? header : source);
        continue;
      }
      const style = family === "style";
      chunks.push(style ? header : "@" + family + (header ? " " + header : ""), " {");
      const start = pending.length;
      for (let i = items.length - 1; i >= 0; --i) {
        const data = ruleData.get(items[i]);
        const child = data === replacing ? next : data;
        if (child.family === "declarations" && !child.source) continue;
        if (pending.length === start) pending.push("\n}");
        pending.push(data, "\n  ");
      }
      if (pending.length !== start) {
        if (source) chunks.push("\n  ", source);
      } else if (style) {
        if (source) chunks.push(" ", source);
        chunks.push(" }");
      } else chunks.push("\n}");
    }
    return chunks.join("");
  }

  function parsedRule(sheet, parent, source, input, context, at) {
    const args = JSON.stringify([source, input, context]);
    if (args.length > 1048576) fail("QuotaExceededError", "규칙 요청이 너무 깁니다");
    const rows = JSON.parse(read(query.insertTree, 0, at, args).text);
    if (typeof rows === "string") fail(rows, "규칙을 이 위치에 넣을 수 없습니다");
    return readRuleTree(sheet, parent, rows)[0];
  }
  function insertChild(object, rule, input, index) {
    const text = toDOMString(input).toWellFormed();
    const at = index >>> 0;
    if (at > rule.items.length) fail("IndexSizeError", "규칙 삽입 위치가 목록을 넘었습니다");
    const added = parsedRule(null, object, ruleNamespaces(rule), text, childContext(rule), at);
    const items = rule.items.slice();
    items.splice(at, 0, added);
    changeRule(rule, "items", items);
    return at;
  }
  function deleteChild(rule, at) {
    if (at >= rule.items.length) fail("IndexSizeError", "삭제할 규칙이 없습니다");
    const items = rule.items.slice();
    const [removed] = items.splice(at, 1);
    changeRule(rule, "items", items);
    ruleData.get(removed).parent = null;
  }
)SPINONJS"
