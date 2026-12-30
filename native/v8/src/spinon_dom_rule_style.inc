R"SPINONJS(
  function styleRuleData(rule, family = "style") {
    const data = owner(ruleData, rule);
    if (data.family !== family) throw new TypeError("해당 선언 규칙 객체가 필요합니다");
    return data;
  }

  function ruleQuery(mode, source, input) {
    const args = JSON.stringify([source, input]);
    if (args.length > 1048576) fail("QuotaExceededError", "규칙 선언 요청이 너무 깁니다");
    return JSON.parse(read(query.ruleStyle, 0, mode, args).text);
  }

  function ruleNamespaces(rule) {
    const sheet = ruleRoot(rule).sheet;
    if (!sheet) return "";
    const items = sheetOwners.get(sheet).items;
    return ruleSource(items.filter(item => ruleData.get(item).type === CSSRule.NAMESPACE_RULE));
  }

  // 시트가 수락한 뒤에만 기존 규칙을 바꾼다. 분리된 트리는 해당 루트만 갱신한다.
  function changeRule(rule, key, value) {
    const next = {...rule, [key]: value};
    const root = ruleRoot(rule);
    if (root.sheet) {
      const state = sheetOwners.get(root.sheet);
      publishRules(state, state.items, true, state.disabled, rule, next);
    } else if (ruleText(root, rule, next).length > 1048576) {
      fail("QuotaExceededError", "스타일 규칙이 너무 깁니다");
    }
    rule[key] = value;
  }

  function replaceSelector(rule, text) {
    const context = childContext(ruleData.get(rule.parent));
    const mode = context === "style" ? 7 : context === "scope" ? 15 : 5;
    const next = ruleQuery(mode, ruleNamespaces(rule), text);
    if (next !== null && next !== rule.header) changeRule(rule, "header", next);
  }

  function ruleStyleFor(object, family = "style") {
    const rule = styleRuleData(object, family);
    if (!rule.style) rule.style = declarationFor(object);
    return rule.style;
  }

  function ruleDeclaration(object, mode, input) {
    const rule = owner(ruleData, object);
    // 이미 파싱한 규칙의 선언 순서는 유지한다. 전체 대입은 새 순서를 계산한다.
    const result = ruleQuery(mode | 8, rule.source, input);
    if (result.write) changeRule(rule, "source", result.cssText);
    return result;
  }
)SPINONJS"
