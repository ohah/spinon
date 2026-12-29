R"SPINONJS(
  function editChildren(receiver, kind, method, args) {
    requireNodeType(receiver, kind, kind === 1 ? "Element" : kind === 3 ? "CharacterData" : "Document");
    // DOMString 변환 중 부모나 형제가 바뀔 수 있다. 변환이 모두 끝난 뒤 위치를 읽는다.
    const items = args.map(value => nodeIds.has(value) ? nodeId(value) : toDOMString(value));
    const id = nodeId(receiver);
    const relative = method === "before" || method === "after" || method === "replaceWith" || method === "remove";
    const owner = relative && read(query.parent, id);
    if (relative && !owner.exists) return false;
    const parent = relative ? owner.value : id;
    const replace = method === "replaceWith" || method === "remove";
    const clear = method === "replaceChildren";
    if (!items.length && !clear && !replace) return true;

    // 같은 노드를 다시 넣으면 마지막 위치만 남는다. 문자열마다 별도의 Text를 만든다.
    const last = new Map();
    let strings = 0, units = 0;
    for (let i = 0; i < items.length; i++) {
      const item = items[i];
      if (typeof item === "number") last.set(item, i);
      else {
        strings++;
        units += item.length;
      }
    }
    if (last.has(0) || treePath(parent).some(ancestor => last.has(ancestor))) {
      fail("HierarchyRequestError", "문서나 부모의 조상을 삽입할 수 없습니다");
    }
    const count = read(query.childCount, parent).value;
    if (!parent && items.length) {
      // 문서에 이미 루트가 있으면 기존 루트의 교체만 허용한다.
      // 여러 인수의 경우 기존 루트가 목록으로 이동하면 문서에서 빠진 것으로 본다.
      const first = count && read(query.childAt, parent, 0).value;
      if (strings || last.size !== 1 || read(query.nodeInfo, items[0]).value !== 1 ||
          (count && !replace && !(items.length > 1 && last.has(first)))) {
        fail("HierarchyRequestError", "앱 문서에는 루트 요소 하나만 넣을 수 있습니다");
      }
    }
    const operations = [];
    const quota = () => fail("QuotaExceededError", "자식 편집이 변경 묶음 한도를 넘었습니다");
    const inserts = last.size + strings * 2;
    if (inserts > 256 || units > 1048576) quota();
    function remove(node) {
      if (last.has(node)) return;
      if (operations.length + inserts >= 256) quota();
      operations.push({ type: "remove", parent, node });
    }

    let anchor = null;
    if (clear) {
      for (let i = 0; i < count; i++) remove(read(query.childAt, parent, i).value);
    } else if (method === "prepend") {
      for (let i = 0; i < count; i++) {
        const node = read(query.childAt, parent, i).value;
        if (!last.has(node)) {
          anchor = node;
          break;
        }
      }
    } else if (relative) {
      if (replace) remove(id);
      if (method === "before" && !last.has(id)) anchor = id;
      else if (items.length) {
        let next = read(query.nextSibling, id);
        while (next.exists && last.has(next.value)) next = read(query.nextSibling, next.value);
        if (next.exists) anchor = next.value;
      }
    }

    let nextId = strings ? read(query.copyIds, 0, strings).value : 0;
    for (let i = 0; i < items.length; i++) {
      const item = items[i];
      let node = item;
      if (typeof item === "string") {
        node = nextId++;
        operations.push({ type: "createText", id: node, data: item });
      } else if (last.get(node) !== i) continue;
      operations.push(anchor === null ? { type: "append", parent, node }
        : { type: "insertBefore", parent, node, before: anchor });
    }
    if (operations.length) commit(operations, "HierarchyRequestError");
    return true;
  }

  // 두 인수의 변환이 끝나기 전에는 위치의 유효성이나 부모를 검사하지 않는다.
  function adjacentMethod(position) {
    switch (asciiLower(position)) {
      case "beforebegin": return "before";
      case "afterbegin": return "prepend";
      case "beforeend": return "append";
      case "afterend": return "after";
      default: fail("SyntaxError", "요소 안팎의 삽입 위치가 올바르지 않습니다");
    }
  }

  Object.assign(Element.prototype, {
    insertAdjacentElement(position, element) {
      requireNodeType(this, 1, "Element");
      requireArguments(arguments.length, 2, "insertAdjacentElement");
      const where = toDOMString(position);
      requireNodeType(element, 1, "Element");
      return editChildren(this, 1, adjacentMethod(where), [element]) ? element : null;
    },
    insertAdjacentText(position, data) {
      requireNodeType(this, 1, "Element");
      requireArguments(arguments.length, 2, "insertAdjacentText");
      const where = toDOMString(position);
      const text = toDOMString(data);
      editChildren(this, 1, adjacentMethod(where), [text]);
    },
  });

  function installChildMethods(proto, kind, methods) {
    const hidden = Object.create(null);
    for (const method of methods) {
      const value = {
        [method](...args) {
          editChildren(this, kind, method, method === "remove" ? [] : args);
        },
      }[method];
      Object.defineProperty(proto, method, { value, configurable: true, enumerable: true, writable: true });
      hidden[method] = true;
    }
    Object.defineProperty(proto, Symbol.unscopables, { value: hidden, configurable: true });
  }
  const parentMethods = ["append", "prepend", "replaceChildren"];
  const childMethods = ["before", "after", "replaceWith", "remove"];
  installChildMethods(Document.prototype, 9, parentMethods);
  installChildMethods(Element.prototype, 1, [...parentMethods, ...childMethods]);
  installChildMethods(CharacterData.prototype, 3, childMethods);
)SPINONJS"
