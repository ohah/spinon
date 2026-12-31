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
        const current = name === "input" ? read(query.inputValue, id, 2) : null;
        let deferredNumber;
        for (const key of names) {
          const attribute = read(query.attribute, id, 0, key);
          if (!attribute.exists) fail("InvalidStateError", "복제 중 속성이 바뀌었습니다");
          let value = attribute.text;
          if (current && !current.exists && current.value !== 3 &&
              key === "type" && asciiLower(value) === "number" &&
              (current.value || /[\r\n]/.test(read(query.attribute, id, 0, "value").text))) {
            // 이전 종류에서 이미 줄바꿈이나 공백을 뺀 경우에만 숫자 판정을 뒤로 미룬다.
            deferredNumber = value;
            value = "text";
          }
          add({ type: "setAttribute", node: index, name: key, value }, key.length + value.length);
        }
        if (current) {
          if (current.exists) {
            add({ type: "preserveInputValue", node: index, value: current.text }, current.text.length);
          } else if (current.value || deferredNumber) {
            // 직접 대입하지 않고 초기값에 적용했던 종류별 보정만 재현한다.
            const original = read(query.attribute, id, 0, "type");
            const list = current.value === 2;
            const temporary = list && !names.includes("multiple");
            const kind = current.value === 3 ? "number" : list ? "email" : "url";
            if (current.value === 3) {
              // 속성 순서에 관계없이 개행 제거 전의 원문으로 다시 판정한다.
              add({ type: "setAttribute", node: index, name: "type", value: "hidden" }, 10);
            }
            if (temporary) {
              add({ type: "setAttribute", node: index, name: "multiple", value: "" }, 8);
            }
            const replay = current.value === 3 || (current.value && (!original.exists || asciiLower(original.text) !== kind));
            if (replay) {
              add({ type: "setAttribute", node: index, name: "type", value: kind }, 4 + kind.length);
            }
            if (deferredNumber || (replay && original.text !== kind)) {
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
