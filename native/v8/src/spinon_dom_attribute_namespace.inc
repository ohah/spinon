R"SPINONJS(
  function findAttributeNS(element, count, method, namespace, localName) {
    requireNodeType(element, 1, "Element");
    requireArguments(count, 2, method);
    // 첫 인자가 다른 이름공간을 가리켜도 두 번째 인자의 변환과 예외는 발생한다.
    const space = namespace == null ? "" : toDOMString(namespace);
    const key = toDOMString(localName);
    // 문서 연결은 이름공간 없는 속성만 다룬다. HostDocument의 이름과 조회 길이 조건을
    // 벗어나면 일치할 수 없다. 일반 HTML 조회처럼 소문자로 변환하지 않는다.
    if (space !== "" || !key || key.length > 1024 || !key.isWellFormed() ||
        // 내장 V8에서도 읽도록 Rust char::is_whitespace의 문자 범위를 직접 적는다.
        /[\0\t-\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]/.test(key)) return null;
    const value = read(query.attribute, nodeId(element), 0, key);
    return value.exists ? {key, text: value.text} : null;
  }

  Object.assign(Element.prototype, {
    getAttributeNS(namespace, localName) {
      const attr = findAttributeNS(this, arguments.length, "getAttributeNS", namespace, localName);
      return attr === null ? null : attr.text;
    },
    hasAttributeNS(namespace, localName) {
      return findAttributeNS(this, arguments.length, "hasAttributeNS", namespace, localName) !== null;
    },
    removeAttributeNS(namespace, localName) {
      const attr = findAttributeNS(this, arguments.length, "removeAttributeNS", namespace, localName);
      if (attr !== null) removeExactAttribute(this, attr.key);
    },
  });
)SPINONJS"
