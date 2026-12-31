R"SPINONJS(
  const classLists = new WeakMap();
  const relLists = new WeakMap();
  const linkRelations = new Set(["noopener", "noreferrer", "opener"]);
  const tokenOwners = new WeakMap();
  const asciiSpace = /[\t\n\f\r ]/;

  function tokenValue(state) {
    return exactAttributeValue(state.element, state.name);
  }

  function tokenSet(state) {
    return splitTokens(tokenValue(state));
  }

  function splitTokens(raw) {
    return new Set((raw || "").split(/[\t\n\f\r ]+/).filter(Boolean));
  }

  function validateToken(token) {
    if (!token) fail("SyntaxError", "토큰은 빈 문자열일 수 없습니다");
    if (asciiSpace.test(token)) fail("InvalidCharacterError", "토큰에 ASCII 공백이 있습니다");
  }

  function changeTokens(list, values, adding) {
    const state = owner(tokenOwners, list);
    // 변환 중 다른 속성 변경이 일어날 수 있다. 모든 변환과 검증 뒤에 현재 값을 읽는다.
    const tokens = values.map(toDOMString);
    for (const token of tokens) validateToken(token);
    const raw = tokenValue(state);
    if (raw === null && !adding) return;
    const next = splitTokens(raw);
    for (const token of tokens) {
      if (adding) next.add(token);
      else next.delete(token);
    }
    setAttributeValue(state.element, state.name, Array.from(next).join(" "));
  }

  function tokenAt(state, index) {
    const tokens = tokenSet(state);
    if (index >= tokens.size) return null;
    for (const token of tokens) if (index-- === 0) return token;
    return null;
  }

  class DOMTokenList {
    constructor() { throw new TypeError("DOMTokenList는 직접 만들 수 없습니다"); }

    get length() { return tokenSet(owner(tokenOwners, this)).size; }
    get value() { return tokenValue(owner(tokenOwners, this)) || ""; }
    set value(value) {
      const {element, name} = owner(tokenOwners, this);
      setAttributeValue(element, name, value);
    }
    toString() { return tokenValue(owner(tokenOwners, this)) || ""; }

    item(index) {
      const state = owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "item");
      return tokenAt(state, index >>> 0);
    }

    contains(value) {
      const state = owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "contains");
      const token = toDOMString(value);
      return tokenSet(state).has(token);
    }

    add(...values) { changeTokens(this, values, true); }
    remove(...values) { changeTokens(this, values, false); }

    toggle(value, force = undefined) {
      const state = owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "toggle");
      const token = toDOMString(value);
      validateToken(token);
      const tokens = tokenSet(state);
      const present = tokens.has(token);
      if (force !== undefined && !!force === present) return present;
      if (present) tokens.delete(token);
      else tokens.add(token);
      setAttributeValue(state.element, state.name, Array.from(tokens).join(" "));
      return !present;
    }

    replace(value, replacement) {
      const state = owner(tokenOwners, this);
      requireArguments(arguments.length, 2, "replace");
      const token = toDOMString(value);
      const next = toDOMString(replacement);
      if (!token || !next) fail("SyntaxError", "교체할 토큰이 비어 있습니다");
      validateToken(token);
      validateToken(next);
      const tokens = tokenSet(state);
      if (!tokens.has(token)) return false;
      // 두 토큰이 이미 있으면 앞선 자리 하나만 남긴다.
      const result = new Set();
      for (const name of tokens) result.add(name === token ? next : name);
      setAttributeValue(state.element, state.name, Array.from(result).join(" "));
      return true;
    }

    supports(value) {
      const {name} = owner(tokenOwners, this);
      requireArguments(arguments.length, 1, "supports");
      const token = toDOMString(value);
      if (name === "rel") return linkRelations.has(asciiLower(token));
      throw new TypeError("class에는 지원 토큰 집합이 없습니다");
    }
  }

  function tokenListFor(element, name) {
    const cache = name === "rel" ? relLists : classLists;
    let list = cache.get(element);
    if (list) return list;
    // 속성 이름과 소유 요소만 보관한다. 렌더러가 다른 경로로 고친 원문도 즉시 읽어야 한다.
    const state = {element, name};
    list = indexed(Object.create(DOMTokenList.prototype),
      () => tokenSet(state).size, index => tokenAt(state, index));
    tokenOwners.set(list, state);
    cache.set(element, list);
    return list;
  }
  installCollection(DOMTokenList, ["entries", "forEach", "keys", "values"]);
)SPINONJS"
