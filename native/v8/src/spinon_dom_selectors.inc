R"SPINONJS(
  function select(node, expected, mode, value, count) {
    requireNodeType(node, expected, expected === 9 ? "Document" : "Element");
    requireArguments(count, 1, ["querySelector", "querySelectorAll", "matches", "closest"][mode]);
    const selector = toDOMString(value);
    if (selector.length > 1024) fail("QuotaExceededError", "선택자 길이 한도를 넘었습니다");
    const result = read(query.selector, nodeId(node), leavingInput ? mode + 4 : mode, selector.toWellFormed());
    if (mode === 2) return result.exists;
    if (mode !== 1) return result.exists ? wrap(result.value) : null;

    // 결과마다 독립된 목록을 만든다. 나중에 분리된 노드도 이 목록이 살아 있는 동안 보존한다.
    const items = result.text ? result.text.split(",").map(value => wrap(Number(value))) : [];
    const list = indexed(Object.create(NodeList.prototype),
      () => items.length, index => index < items.length ? items[index] : null);
    staticItems.set(list, items);
    return list;
  }

  for (const type of [Document, Element]) {
    const expected = type === Document ? 9 : 1;
    Object.assign(type.prototype, {
      querySelector(selector) { return select(this, expected, 0, selector, arguments.length); },
      querySelectorAll(selector) { return select(this, expected, 1, selector, arguments.length); },
    });
  }
  Object.assign(Element.prototype, {
    matches(selector) { return select(this, 1, 2, selector, arguments.length); },
    closest(selector) { return select(this, 1, 3, selector, arguments.length); },
  });
)SPINONJS"
