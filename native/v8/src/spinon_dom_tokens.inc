R"SPINONJS(
  const classLists = new WeakMap();
  const tokenOwners = new WeakMap();
  const asciiSpace = /[\t\n\f\r ]/;

  function classTokens(raw) {
    return new Set((raw || "").split(/[\t\n\f\r ]+/).filter(Boolean));
  }

  function validateToken(token) {
    if (!token) fail("SyntaxError", "토큰은 빈 문자열일 수 없습니다");
    if (asciiSpace.test(token)) fail("InvalidCharacterError", "토큰에 ASCII 공백이 있습니다");
  }

  function changeTokens(list, values, adding) {
    const element = owner(tokenOwners, list);
    // 변환 중 다른 속성 변경이 일어날 수 있다. 모든 변환과 검증 뒤에 현재 값을 읽는다.
    const tokens = values.map(toDOMString);
    for (const token of tokens) validateToken(token);
    const raw = getAttributeValue(element, "class");
    if (raw === null && !adding) return;
    const next = classTokens(raw);
    for (const token of tokens) {
      if (adding) next.add(token);
      else next.delete(token);
    }
    setAttributeValue(element, "class", Array.from(next).join(" "));
  }

  function tokenAt(element, index) {
    const tokens = classTokens(getAttributeValue(element, "class"));
    if (index >= tokens.size) return null;
    for (const token of tokens) if (index-- === 0) return token;
    return null;
  }

  class DOMTokenList {
    constructor() { throw new TypeError("DOMTokenList는 직접 만들 수 없습니다"); }

    get length() { return classTokens(getAttributeValue(owner(tokenOwners, this), "class")).size; }
    get value() { return getAttributeValue(owner(tokenOwners, this), "class") || ""; }
    set value(value) { setAttributeValue(owner(tokenOwners, this), "class", value); }
    toString() { return getAttributeValue(owner(tokenOwners, this), "class") || ""; }

    item(index) {
      const element = owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "item");
      return tokenAt(element, index >>> 0);
    }

    contains(value) {
      const element = owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "contains");
      const token = toDOMString(value);
      return classTokens(getAttributeValue(element, "class")).has(token);
    }

    add(...values) { changeTokens(this, values, true); }
    remove(...values) { changeTokens(this, values, false); }

    toggle(value, force = undefined) {
      const element = owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "toggle");
      const token = toDOMString(value);
      validateToken(token);
      const tokens = classTokens(getAttributeValue(element, "class"));
      const present = tokens.has(token);
      if (force !== undefined && !!force === present) return present;
      if (present) tokens.delete(token);
      else tokens.add(token);
      setAttributeValue(element, "class", Array.from(tokens).join(" "));
      return !present;
    }

    replace(value, replacement) {
      const element = owner(tokenOwners, this);
      requireArguments(arguments.length, 2, "replace");
      const token = toDOMString(value);
      const next = toDOMString(replacement);
      if (!token || !next) fail("SyntaxError", "교체할 토큰이 비어 있습니다");
      validateToken(token);
      validateToken(next);
      const tokens = classTokens(getAttributeValue(element, "class"));
      if (!tokens.has(token)) return false;
      // 두 토큰이 이미 있으면 앞선 자리 하나만 남긴다.
      const result = new Set();
      for (const name of tokens) result.add(name === token ? next : name);
      setAttributeValue(element, "class", Array.from(result).join(" "));
      return true;
    }

    supports(value) {
      owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "supports");
      toDOMString(value);
      throw new TypeError("class에는 지원 토큰 집합이 없습니다");
    }
  }

  function classListFor(element) {
    let list = classLists.get(element);
    if (list) return list;
    list = indexed(Object.create(DOMTokenList.prototype),
      () => classTokens(getAttributeValue(element, "class")).size, index => tokenAt(element, index));
    tokenOwners.set(list, element);
    classLists.set(element, list);
    return list;
  }
  installCollection(DOMTokenList, ["entries", "forEach", "keys", "values"]);
)SPINONJS"
