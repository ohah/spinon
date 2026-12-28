R"SPINONJS(
  function replaceOne(parent, child, old) {
    const parentId = nodeId(parent), childId = nodeId(child), oldId = nodeId(old);
    const type = nodeType(parent);
    if ((type !== 1 && type !== 9) || treePath(parentId).includes(childId)) {
      fail("HierarchyRequestError", "이 위치에 자식을 넣을 수 없습니다");
    }
    const owner = oldId === 0 ? null : read(query.parent, oldId);
    if (!owner?.exists || owner.value !== parentId) {
      fail("NotFoundError", "교체할 노드가 이 부모의 자식이 아닙니다");
    }
    if (childId === 0 || (type === 9 && nodeType(child) !== 1)) {
      fail("HierarchyRequestError", "앱 문서의 자식 종류에 맞지 않습니다");
    }
    if (childId !== oldId) {
      // 이전 자식을 기준으로 이동하면 새 자식이 바로 다음 형제여도 기준점이 유지된다.
      commit([
        { type: "insertBefore", parent: parentId, node: childId, before: oldId },
        { type: "remove", parent: parentId, node: oldId },
      ], "HierarchyRequestError");
    }
    return old;
  }

  function splitData(node, offset) {
    const id = nodeId(node);
    const data = checkedText(dataRange(node, offset));
    const parent = read(query.parent, id);
    const next = parent.exists && read(query.nextSibling, id);
    const start = data.slice(0, offset), end = data.slice(offset);
    const created = read(query.nextId, 0).value;
    const sibling = new Text(constructionKey, created);
    if (!registerNodeWrapper(created, sibling)) {
      fail("InvalidStateError", "분할한 Text 객체를 등록하지 못했습니다");
    }
    try {
      const operations = [
        { type: "setText", node: id, data: start },
        { type: "createText", id: created, data: end },
      ];
      if (parent.exists) {
        operations.push(next.exists
          ? { type: "insertBefore", parent: parent.value, node: created, before: next.value }
          : { type: "append", parent: parent.value, node: created });
      }
      commit(operations);
    } catch (error) {
      unregisterNodeWrapper(created, sibling);
      throw error;
    }
    return sibling;
  }

  function adjacentText(id) {
    const parent = read(query.parent, id);
    if (!parent.exists) return read(query.textContent, id).text;
    const count = read(query.childCount, parent.value).value;
    let first = 0;
    for (let i = 0; i < count; i++) {
      const child = read(query.childAt, parent.value, i).value;
      if (child === id) break;
      if (read(query.nodeInfo, child).value !== 3) first = i + 1;
    }
    const parts = [];
    let length = 0;
    for (let i = first; i < count; i++) {
      const child = read(query.childAt, parent.value, i).value;
      if (read(query.nodeInfo, child).value !== 3) break;
      const data = read(query.textContent, child).text;
      length += data.length;
      if (length > 16777216) fail("QuotaExceededError", "인접 텍스트 조회 한도를 넘었습니다");
      parts.push(data);
    }
    return parts.join("");
  }

  function normalizeChildren(root) {
    // 직접 자식 순서로 연속 구간을 찾고, 자손은 재귀 대신 ID 스택으로 순회한다.
    const pending = [root], operations = [];
    let units = 0;
    function add(operation) {
      if (operations.length >= 256) fail("QuotaExceededError", "병합 작업 수 한도를 넘었습니다");
      operations.push(operation);
    }
    while (pending.length) {
      const parent = pending.pop();
      const count = read(query.childCount, parent).value;
      let first = null, parts = [];
      function flush() {
        if (parts.length > 1) add({ type: "setText", node: first, data: parts.join("") });
        first = null;
        parts = [];
      }
      for (let i = 0; i < count; i++) {
        const node = read(query.childAt, parent, i).value;
        if (read(query.nodeInfo, node).value !== 3) {
          flush();
          pending.push(node);
          continue;
        }
        const data = read(query.textContent, node).text;
        if (first === null && data.length) {
          first = node;
          parts.push(data);
          continue;
        }
        add({ type: "remove", parent, node });
        if (data.length) {
          units += data.length + (parts.length === 1 ? parts[0].length : 0);
          if (units > 1048576) fail("QuotaExceededError", "병합한 문자열의 길이 한도를 넘었습니다");
          parts.push(data);
        }
      }
      flush();
    }
    if (operations.length) commit(operations);
  }
)SPINONJS"
