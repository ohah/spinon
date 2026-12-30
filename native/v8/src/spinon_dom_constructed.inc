R"SPINONJS(
  function constructSheet(sheet, options) {
    if (options != null && typeof options !== "object" && typeof options !== "function") {
      throw new TypeError("시트 생성 옵션은 객체여야 합니다");
    }
    // 사전의 속성 조회 순서도 관찰된다. 생성 시트에는 대체 제목 집합이 없다.
    void options?.alternate;
    const disabled = Boolean(options?.disabled);
    const media = options?.media;
    const conditions = media === undefined ? [] : parseMedia(media);
    const state = {node: null, title: null, token: "", constructed: true, disabled, conditions,
      edited: true, items: [], css: ""};
    listForRules(state);
    sheetOwners.set(sheet, state);
  }

  function replaceSheet(sheet, input, count, method) {
    const state = owner(sheetOwners, sheet);
    requireArguments(count, 1, method);
    const source = toDOMString(input).toWellFormed();
    if (!state.constructed) fail("NotAllowedError", "생성한 시트만 교체할 수 있습니다");
    if (source.length > 1048576) fail("QuotaExceededError", "시트가 너무 깁니다");
    const rows = JSON.parse(read(query.parseSheet, 0, 0, source).text);
    const old = state.items;
    publishRules(state, readRuleTree(sheet, null, rows), true, state.disabled);
    for (const item of old) ruleData.get(item).sheet = null;
  }

  // 문서가 수락한 뒤에만 배열과 시트의 상태를 교체한다. 중복과 시트별 경계를 유지한다.
  const adopted = [];
  function sendSheets(items, replacing, css, disabled, conditions) {
    const parts = [];
    let length = 2;
    for (let i = 0; i < items.length; ++i) {
      const state = owner(sheetOwners, items[i]);
      const updated = replacing === state;
      const source = updated ? css : state.css;
      if ((updated ? disabled : state.disabled) || !source) continue;
      const media = (updated ? conditions : state.conditions).join(", ");
      const text = media && media !== "all" && media !== "screen"
        ? "@media " + media + " {\n" + source + "\n}" : source;
      const part = JSON.stringify(text);
      length += part.length + Number(parts.length > 0);
      if (length > 1048576) fail("QuotaExceededError", "문서에 연결할 시트가 너무 큽니다");
      parts.push(part);
    }
    commit([{type: "adoptStyleSheets", sheets: "[" + parts.join(",") + "]"}]);
  }

  function updateAdoption(state, css, disabled, conditions) {
    for (let i = 0; i < adopted.length; ++i) {
      if (sheetOwners.get(adopted[i]) === state) {
        sendSheets(adopted, state, css, disabled, conditions);
        break;
      }
    }
  }

  function putSheet(index, value) {
    Object.defineProperty(adopted, index, {value, enumerable: true, writable: true, configurable: true});
  }
  function copySheets(end) {
    const result = [];
    for (let i = 0; i < end; ++i) result.push(adopted[i]);
    return result;
  }
  function resizeSheets(value) {
    const size = +value;
    if ((size >>> 0) !== size) throw new RangeError("잘못된 시트 목록 길이입니다");
    if (size > adopted.length) return false;
    if (size < adopted.length) {
      sendSheets(copySheets(size));
      adopted.length = size;
    }
    return true;
  }
  function writeSheet(index, value) {
    if (index > adopted.length) return false;
    if (!owner(sheetOwners, value).constructed) fail("NotAllowedError", "생성 시트만 연결할 수 있습니다");
    const next = copySheets(adopted.length);
    next[index] = value;
    sendSheets(next);
    putSheet(index, value);
    return true;
  }

  const adoptedList = new Proxy(adopted, {
    set(target, key, value, receiver) {
      if (key === "length") return resizeSheets(value);
      if (indexKey(key)) return writeSheet(Number(key), value);
      return Reflect.set(target, key, value, receiver);
    },
    defineProperty(target, key, descriptor) {
      if (key !== "length" && !indexKey(key)) return Reflect.defineProperty(target, key, descriptor);
      if ("get" in descriptor || "set" in descriptor || descriptor.writable === false) return false;
      if (key === "length") {
        if (descriptor.configurable || descriptor.enumerable) return false;
        return !("value" in descriptor) || resizeSheets(descriptor.value);
      }
      if (descriptor.configurable === false || descriptor.enumerable === false) return false;
      return writeSheet(Number(key), descriptor.value);
    },
    deleteProperty(target, key) {
      if (key === "length") return false;
      if (!indexKey(key)) return Reflect.deleteProperty(target, key);
      return Number(key) === target.length - 1 && resizeSheets(target.length - 1);
    },
    preventExtensions() { return false; },
  });

  Object.defineProperty(Document.prototype, "adoptedStyleSheets", {
    enumerable: true, configurable: true,
    get() {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      return adoptedList;
    },
    set(value) {
      if (this !== document || value === null ||
          (typeof value !== "object" && typeof value !== "function")) {
        throw new TypeError("문서에 연결할 시트 목록이 필요합니다");
      }
      // 먼저 전체 원소를 CSSStyleSheet로 변환한다. 생성 여부는 적용 단계에서 검사한다.
      const next = [];
      for (const item of value) {
        owner(sheetOwners, item);
        next.push(item);
      }
      const invalid = next.findIndex(item => !sheetOwners.get(item).constructed);
      if (invalid !== -1) next.length = invalid;
      sendSheets(next);
      adopted.length = 0;
      for (let i = 0; i < next.length; ++i) putSheet(i, next[i]);
      if (invalid !== -1) fail("NotAllowedError", "생성 시트만 연결할 수 있습니다");
    },
  });
)SPINONJS"
