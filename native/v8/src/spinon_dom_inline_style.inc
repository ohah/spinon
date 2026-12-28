R"SPINONJS(
  // 각 읽기는 HostDocument에서 시작한다. 직접 속성 대입과 렌더러의 변경도 다음 호출에 보인다.
  const inlineStyles = new WeakMap();
  const serializedStyle = new WeakSet();
  const inlineIndex = key => typeof key === "string" && /^(0|[1-9][0-9]*)$/.test(key)
    && Number(key) < 4294967295;
  function inlineData(element, mode = 0, input = "") {
    if (input.length > 1048576) fail("QuotaExceededError", "인라인 선언 요청이 너무 깁니다");
    const result = read(query.inlineStyle, nodeId(element), serializedStyle.has(element) ? mode | 8 : mode, input);
    if (!result.exists) fail("InvalidStateError", "인라인 선언을 읽을 수 없습니다");
    return JSON.parse(result.text);
  }
  function editableStyle(style) {
    const owner = ownerOfStyle(style);
    if (inlineStyles.get(owner) !== style) readOnlyStyle.call(style);
    return owner;
  }
  function writeStyle(element, mode, input) {
    const data = inlineData(element, mode, input);
    // 결과 크기 협상 뒤 한 번만 제출한다. 작성자 검사와 실패 원자성은 일반 DOM 변경과 같다.
    if (data.write) {
      commit([{type:"setAttribute",node:nodeId(element),name:"style",value:data.cssText}]);
      serializedStyle.add(element);
    }
    return data.value;
  }
  function setInlineValue(style, name, value, priority) {
    const element = editableStyle(style);
    if (priority && asciiLower(priority) !== "important") return;
    if (!value) {
      writeStyle(element, 3, name);
    } else {
      writeStyle(element, priority ? 2 : 1, JSON.stringify([name,value]));
    }
  }
  function styleProperty(style, name) {
    const element = ownerOfStyle(style);
    return inlineStyles.get(element) === style ? inlineData(element, 0, name).value
      : computedValue(element, asciiLower(name));
  }
  function propertyNamesOf(style) {
    const element = ownerOfStyle(style);
    return inlineStyles.get(element) === style ? inlineData(element).names : [];
  }
  function inlineStyleFor(element) {
    requireNodeType(element, 1, "Element");
    let style = inlineStyles.get(element);
    if (style) return style;
    const names = () => inlineData(element).names;
    style = new Proxy(Object.create(CSSStyleDeclaration.prototype), {
      get(target, key, receiver) {
        if (inlineIndex(key)) return names()[Number(key)];
        return Reflect.get(target, key, receiver);
      },
      has(target, key) {
        if (inlineIndex(key)) return Number(key) < names().length;
        return Reflect.has(target, key);
      },
      set(target, key, value, receiver) {
        return inlineIndex(key) || Reflect.set(target, key, value, receiver);
      },
      defineProperty(target, key, descriptor) {
        return !inlineIndex(key) && Reflect.defineProperty(target, key, descriptor);
      },
      deleteProperty(target, key) {
        if (inlineIndex(key)) return Number(key) >= names().length;
        return Reflect.deleteProperty(target, key);
      },
      ownKeys(target) {
        return names().map((_, i) => String(i)).concat(Reflect.ownKeys(target));
      },
      getOwnPropertyDescriptor(target, key) {
        if (!inlineIndex(key)) return Reflect.getOwnPropertyDescriptor(target, key);
        const value = names()[Number(key)];
        return value === undefined ? undefined : {value, enumerable:true, configurable:true, writable:false};
      },
      preventExtensions() { return false; },
    });
    inlineStyles.set(element, style);
    styleOwner.set(style, element);
    return style;
  }
  Object.defineProperty(Element.prototype, "style", {
    enumerable:true, configurable:true,
    get() { return inlineStyleFor(this); },
    set(value) { inlineStyleFor(this).cssText = value; },
  });

  // 계산 스타일의 조회 목록은 기존에 지원한 값만 유지한다.
  for (const [key, name] of [
    ["backgroundColor","background-color"], ["opacity","opacity"],
    ["margin","margin"], ["padding","padding"], ["border","border"],
    ["left","left"], ["top","top"], ["right","right"], ["bottom","bottom"],
    ["minWidth","min-width"], ["minHeight","min-height"],
    ["maxWidth","max-width"], ["maxHeight","max-height"],
    ["lineHeight","line-height"], ["fontWeight","font-weight"], ["textAlign","text-align"],
    ...["margin","padding"].flatMap(k => ["Top","Right","Bottom","Left"].map(side =>
      [k + side, k + "-" + asciiLower(side)])),
  ]) {
    for (const property of new Set([key,name])) defineDeclarationProperty(property,name);
  }
)SPINONJS"
