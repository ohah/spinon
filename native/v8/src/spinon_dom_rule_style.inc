R"SPINONJS(
  function styleRuleData(rule) {
    const data = owner(ruleData, rule);
    if (data.selector === null) throw new TypeError("CSSStyleRule 객체가 필요합니다");
    return data;
  }

  function ruleQuery(mode, source, input) {
    const args = JSON.stringify([source, input]);
    if (args.length > 1048576) fail("QuotaExceededError", "규칙 선언 요청이 너무 깁니다");
    return JSON.parse(read(query.ruleStyle, 0, mode, args).text);
  }

  function ruleNamespaces(rule) {
    if (!rule.sheet) return "";
    const items = sheetOwners.get(rule.sheet).items;
    return ruleSource(items.filter(item => ruleData.get(item).type === CSSRule.NAMESPACE_RULE));
  }

  // 시트 확정이 실패하면 규칙 문자열과 선언 객체 모두 이전 값을 유지한다.
  function setRuleText(rule, text) {
    if (text.length > 1048576) fail("QuotaExceededError", "스타일 규칙이 너무 깁니다");
    if (rule.sheet) {
      const state = sheetOwners.get(rule.sheet);
      publishRules(state, state.items, true, state.disabled, rule, text);
    }
    rule.text = text;
  }

  function replaceSelector(rule, text) {
    const next = ruleQuery(5, ruleNamespaces(rule), text);
    if (next === null || next === rule.selector) return;
    // 처음의 선택자와 전체 표기는 같은 파서가 직렬화했다.
    setRuleText(rule, next + rule.text.slice(rule.selector.length));
    rule.selector = next;
  }

  function ruleStyleFor(object) {
    const rule = styleRuleData(object);
    if (!rule.style) rule.style = declarationFor(object);
    return rule.style;
  }

  // 선언은 처음 읽을 때만 분리한다. 중첩 규칙은 선언을 교체해도 그대로 남는다.
  function ruleDeclaration(object, mode, input) {
    const rule = styleRuleData(object);
    if (!rule.block) {
      const [source, nested] = ruleQuery(6, rule.previousNamespaces ?? ruleNamespaces(rule), rule.text);
      rule.block = {source, nested};
    }
    const block = rule.block;
    // 이미 파싱한 규칙의 선언 순서는 유지한다. 전체 대입은 새 순서를 계산한다.
    const result = ruleQuery(mode | 8, block.source, input);
    if (result.write) {
      const css = result.cssText;
      const declarations = css ? (block.nested ? "\n  " : " ") + css : "";
      setRuleText(rule, rule.selector + " {" + declarations + (block.nested || " }"));
      block.source = css;
    }
    return result;
  }
)SPINONJS"
