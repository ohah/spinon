R"SPINONJS(
  function copyNode(source, deep) {
    const id = nodeId(source);
    if (!id) fail("NotSupportedError", "앱 문서는 하나만 만들 수 있습니다");
    const pending = [{ id, parent: -1 }];
    const operations = [];
    let units = 0;
    function add(operation, size = 0) {
      units += size;
      if (operations.length >= 256 || units > 1048576) {
        fail("QuotaExceededError", "복사할 노드가 변경 묶음 한도를 넘었습니다");
      }
      operations.push(operation);
    }

    // 공개 프로퍼티나 이벤트 리스너를 읽지 않고 원본의 문서 상태만 복사한다.
    let element;
    for (let index = 0; index < pending.length; index++) {
      const { id, parent } = pending[index];
      const kind = read(query.nodeInfo, id).value;
      if (!index) element = kind === 1;
      if (kind === 3) {
        const data = read(query.textContent, id).text;
        add({ type: "createText", id: index, data }, data.length);
      } else {
        const [name, ...names] = JSON.parse(read(query.copyNames, id).text);
        add({ type: "createElement", id: index, name, namespace: htmlNamespace },
          name.length + htmlNamespace.length);
        for (const key of names) {
          const attribute = read(query.attribute, id, 0, key);
          if (!attribute.exists) fail("InvalidStateError", "복제 중 속성이 바뀌었습니다");
          add({ type: "setAttribute", node: index, name: key, value: attribute.text },
            key.length + attribute.text.length);
        }
        if (name === "input") {
          const current = read(query.inputValue, id, 2);
          if (current.exists) {
            add({ type: "preserveInputValue", node: index, value: current.text }, current.text.length);
          } else if (current.value === 1 || current.value === 2) {
            // 초기값을 계속 따라가도록 같은 묶음 안에서 주소 보정만 재현한다.
            const original = read(query.attribute, id, 0, "type");
            const list = current.value === 2;
            const temporary = list && !names.includes("multiple");
            const kind = list ? "email" : "url";
            if (temporary) {
              add({ type: "setAttribute", node: index, name: "multiple", value: "" }, 8);
            }
            if (!original.exists || asciiLower(original.text) !== kind) {
              add({ type: "setAttribute", node: index, name: "type", value: kind }, 4 + kind.length);
              if (original.exists) {
                add({ type: "setAttribute", node: index, name: "type", value: original.text }, 4 + original.text.length);
              } else {
                add({ type: "removeAttribute", node: index, name: "type" }, 4);
              }
            }
            if (temporary) add({ type: "removeAttribute", node: index, name: "multiple" }, 8);
          }
        }
        if (deep) {
          const count = read(query.childCount, id).value;
          // 루트 한 건과 자식별 생성·연결 두 건씩이 필요하다.
          if (pending.length + count > 128) {
            fail("QuotaExceededError", "복사할 자손이 변경 묶음 한도를 넘었습니다");
          }
          for (let n = 0; n < count; n++) {
            pending.push({ id: read(query.childAt, id, n).value, parent: index });
          }
        }
      }
      if (parent >= 0) add({ type: "append", parent, node: index });
    }

    // 연속 번호는 묶음 제출 시 소비한다. 자손 객체는 첫 조회 시에만 만든다.
    const start = read(query.copyIds, 0, pending.length).value;
    for (const op of operations) {
      if (op.type === "createElement" || op.type === "createText") {
        op.id += start;
      } else {
        op.node += start;
        if (op.type === "append") op.parent += start;
      }
    }
    const copy = element ? elementWrapper(operations[0].name, start) : new Text(constructionKey, start);
    if (!registerNodeWrapper(start, copy)) {
      fail("InvalidStateError", "복제된 노드의 객체를 등록할 수 없습니다");
    }
    try {
      commit(operations);
    } catch (error) {
      unregisterNodeWrapper(start, copy);
      throw error;
    }
    if (element && serializedStyle.has(source)) serializedStyle.add(copy);
    return copy;
  }
)SPINONJS"
