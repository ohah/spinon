R"SPINONJS(
  function findAttributeNS(element, count, method, namespace, localName) {
    requireNodeType(element, 1, "Element");
    requireArguments(count, 2, method);
    // 첫 인자가 다른 이름공간을 가리켜도 두 번째 인자의 변환과 예외는 발생한다.
    const space = namespace == null ? "" : toDOMString(namespace);
    const key = toDOMString(localName);
    // 이름공간 없는 속성만 저장한다. 일반 HTML 조회처럼 소문자로 변환하지 않는다.
    const text = space === "" ? exactAttributeValue(element, key) : null;
    return text === null ? null : {key, text};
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
