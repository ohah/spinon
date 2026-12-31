R"SPINONJS(
(() => {
  const query = {
    nodeInfo: 1,
    parent: 2,
    childCount: 3,
    childAt: 4,
    nextSibling: 5,
    textContent: 6,
    attribute: 7,
    nextId: 8,
    selector: 9,
    layout: 10,
    inlineStyle: 11,
    equal: 12,
    copyNames: 13,
    copyIds: 14,
    elementName: 15,
    selection: 16,
    inputValue: 17,
    activeInput: 18,
    sheet: 19,
    sheetRule: 20,
    ruleStyle: 21,
    insertTree: 22,
    parseSheet: 23,
    mediaList: 24,
    textValidity: 25,
    validationMessage: 26,
  };
  const htmlNamespace = "http://www.w3.org/1999/xhtml";
  const nodeIds = new WeakMap();
  const exceptionValues = new WeakMap();
  const constructionKey = {};
  const internal = spinon.__internal;
  const readDocument = internal.readDocument;
  const getNodeWrapper = internal.getNodeWrapper;
  const registerNodeWrapper = internal.registerNodeWrapper;
  const unregisterNodeWrapper = internal.unregisterNodeWrapper;

  if (
    typeof getNodeWrapper !== "function" ||
    typeof registerNodeWrapper !== "function" ||
    typeof unregisterNodeWrapper !== "function" ||
    !Reflect.deleteProperty(internal, "getNodeWrapper") ||
    !Reflect.deleteProperty(internal, "registerNodeWrapper") ||
    !Reflect.deleteProperty(internal, "unregisterNodeWrapper")
  ) {
    throw new Error("DOM wrapper registry를 앱 JavaScript에서 감출 수 없습니다");
  }

  class DOMException extends Error {
    constructor(message = "", name = "Error") {
      const exceptionMessage = toDOMString(message);
      super(exceptionMessage);
      delete this.message;
      exceptionValues.set(this, {
        name: toDOMString(name),
        message: exceptionMessage,
      });
    }
  }

  Object.defineProperties(DOMException.prototype, {
    code: {
      get() {
        const values = exceptionValues.get(this);
        if (values === undefined) throw new TypeError("DOMException receiver가 아닙니다");
        return exceptionCodes.get(values.name) ?? 0;
      },
      enumerable: true,
      configurable: true,
    },
    name: {
      get() {
        const values = exceptionValues.get(this);
        if (values === undefined) throw new TypeError("DOMException receiver가 아닙니다");
        return values.name;
      },
      enumerable: true,
      configurable: true,
    },
    message: {
      get() {
        const values = exceptionValues.get(this);
        if (values === undefined) throw new TypeError("DOMException receiver가 아닙니다");
        return values.message;
      },
      enumerable: true,
      configurable: true,
    },
  });
  Object.defineProperty(DOMException.prototype, Symbol.toStringTag, {
    value: "DOMException",
    configurable: true,
  });

  function fail(name, message) {
    throw new DOMException(message, name);
  }

  function toDOMString(value) {
    if (typeof value === "symbol") throw new TypeError("Symbol은 DOMString으로 변환할 수 없습니다");
    return `${value}`;
  }

  function requireArguments(actual, required, method) {
    if (actual < required) {
      throw new TypeError(`${method} 호출에 인수가 부족합니다`);
    }
  }

  function read(kind, nodeId, index = 0, name = "") {
    try {
      return readDocument(kind, nodeId, index, name);
    } catch (error) {
      if (error instanceof DOMException) throw error;
      const message = error && error.message ? error.message : String(error);
      if (kind === query.selector && message.startsWith("SyntaxError:")) {
        fail("SyntaxError", message);
      }
      if (message.startsWith("NotSupportedError:")) fail("NotSupportedError", message);
      if (message.startsWith("QuotaExceededError:")) {
        fail("QuotaExceededError", message);
      }
      throw error;
    }
  }

  function nodeId(node) {
    const id = nodeIds.get(node);
    if (id === undefined) throw new TypeError("Node 객체가 필요합니다");
    return id;
  }

  function nodeType(node) {
    const id = nodeId(node);
    return id === 0 ? 9 : read(query.nodeInfo, id).value;
  }

  function readParent(node) {
    const id = nodeId(node);
    if (id === 0) return null;
    const parent = read(query.parent, id);
    return parent.exists ? wrap(parent.value) : null;
  }

  function requireNodeType(node, expected, label) {
    if (nodeType(node) !== expected) {
      throw new TypeError(`${label} 객체가 필요합니다`);
    }
  }

  function getAttributeValue(node, name) {
    requireNodeType(node, 1, "Element");
    return exactAttributeValue(node, asciiLower(toDOMString(name)));
  }

  function exactAttributeValue(node, key) {
    // 쓰기 문법을 검사하지 않는다. 호스트가 보관할 수 없는 이름은 일치할 수 없다.
    if (!storedAttributeName(key)) return null;
    const result = read(query.attribute, nodeId(node), 0, key);
    return result.exists ? result.text : null;
  }

  function attributeNames(node) {
    requireNodeType(node, 1, "Element");
    return JSON.parse(read(query.copyNames, nodeId(node), 1).text).slice(1);
  }

  function setAttributeValue(node, name, value) {
    requireNodeType(node, 1, "Element");
    // 값의 문자열 변환도 이름 문법 검사 전에 끝내야 한다.
    const raw = toDOMString(name);
    const text = toDOMString(value);
    const key = attributeName(raw);
    commit([{
      type: "setAttribute",
      node: nodeId(node),
      name: key,
      value: text,
    }], "InvalidCharacterError");
    if (key === "title") rememberTitle(node, text);
    if (key === "media") rememberMedia(node, text);
    if (key === "style") serializedStyle.delete(node);
  }

  function removeAttributeValue(node, name) {
    requireNodeType(node, 1, "Element");
    const key = asciiLower(toDOMString(name));
    if (exactAttributeValue(node, key) !== null) removeExactAttribute(node, key);
  }

  function removeExactAttribute(node, key) {
    commit([{
      type: "removeAttribute",
      node: nodeId(node),
      name: key,
    }], "InvalidCharacterError");
    if (key === "title") rememberTitle(node, null);
    if (key === "media") rememberMedia(node, "");
    if (key === "style") serializedStyle.delete(node);
  }

  // C++에서 거절될 입력은 nextId를 예약하기 전에 검사한다.
  function checkedText(text) {
    if (text.length > 1048576) fail("QuotaExceededError", "텍스트 길이 한도를 넘었습니다");
    return text;
  }

  function nullableText(value) {
    return value === null || value === undefined ? "" : toDOMString(value);
  }

  function setTextValue(node, text) {
    commit([{ type: "setText", node: nodeId(node), data: checkedText(text) }]);
  }

  function replaceText(element, text) {
    checkedText(text);
    const parent = nodeId(element);
    const count = read(query.childCount, parent).value;
    if (count + (text.length ? 2 : 0) > 256) {
      fail("QuotaExceededError", "자식 교체가 문서 변경 묶음 한도를 넘었습니다");
    }
    const operations = [];
    for (let i = 0; i < count; i++) {
      const child = read(query.childAt, parent, i);
      operations.push({type: "remove", parent, node: child.value});
    }
    if (text.length) {
      // 새 노드는 부모에 연결된다. JS 객체는 최초 조회 시에만 등록한다.
      const id = read(query.nextId, 0).value;
      operations.push({type: "createText", id, data: text}, {type: "append", parent, node: id});
    }
    if (operations.length) commit(operations);
  }

  function commit(operations, failureName = "InvalidStateError") {
    try {
      spinon.__internal.commitDocumentBatch(operations);
    } catch (error) {
      if (error instanceof DOMException) throw error;
      const message = error && error.message ? error.message : String(error);
      if (error && error.name === "QuotaExceededError") {
        fail("QuotaExceededError", message);
      }
      fail(failureName, message);
    }
  }

  function asciiLower(value) {
    return value.replace(/[A-Z]/g, (letter) => letter.toLowerCase());
  }

  function storedAttributeName(key) {
    return key.length > 0 && key.length <= 1024 && key.isWellFormed() && !/[\0\t\n\f\r ]/.test(key);
  }

  function attributeName(name) {
    if (!storedAttributeName(name) || /[\/=>]/.test(name)) {
      fail("InvalidCharacterError", "속성 이름이 지원 범위에 맞지 않습니다");
    }
    return asciiLower(name);
  }

  class Node {
    constructor(key, id) {
      if (key !== constructionKey) throw new TypeError("Node를 직접 만들 수 없습니다");
      nodeIds.set(this, id);
    }

    get nodeType() {
      return nodeType(this);
    }

    get nodeName() {
      const id = nodeId(this);
      return id === 0 ? "#document" : read(query.nodeInfo, id).text;
    }

    get parentNode() {
      return readParent(this);
    }

    get parentElement() {
      const parent = readParent(this);
      return parent !== null && nodeType(parent) === 1 ? parent : null;
    }

    get childNodes() {
      return collection(this, false);
    }

    get lastChild() {
      return childAt(this, read(query.childCount, nodeId(this)).value - 1);
    }

    get previousSibling() {
      return sibling(this, false, false);
    }

    get isConnected() {
      for (let node = this; node !== null; node = readParent(node)) {
        if (node === document) return true;
      }
      return false;
    }

    get firstChild() {
      const child = read(query.childAt, nodeId(this), 0);
      return child.exists ? wrap(child.value) : null;
    }

    get nextSibling() {
      const id = nodeId(this);
      if (id === 0) return null;
      const next = read(query.nextSibling, id);
      return next.exists ? wrap(next.value) : null;
    }

    get textContent() {
      const id = nodeId(this);
      return id === 0 ? null : read(query.textContent, id).text;
    }

    set textContent(value) {
      const type = nodeType(this);
      const text = nullableText(value);
      if (type === 3) setTextValue(this, text);
      else if (type === 1) replaceText(this, text);
    }

    get nodeValue() {
      return nodeType(this) === 3 ? read(query.textContent, nodeId(this)).text : null;
    }

    set nodeValue(value) {
      const type = nodeType(this);
      const text = nullableText(value);
      if (type === 3) setTextValue(this, text);
    }

    get ownerDocument() {
      return nodeId(this) === 0 ? null : document;
    }

    getRootNode(options = undefined) {
      const id = nodeId(this);
      if (options != null) {
        if (typeof options !== "object" && typeof options !== "function") {
          throw new TypeError("getRootNode 옵션에 객체가 필요합니다");
        }
        // ShadowRoot는 없지만 사전 변환은 현재 부모 경로를 읽기 전에 수행한다.
        void options.composed;
      }
      const path = treePath(id);
      return wrap(path[path.length - 1]);
    }

    compareDocumentPosition(other) {
      const id = nodeId(this);
      requireArguments(arguments.length, 1, "compareDocumentPosition");
      return comparePosition(id, nodeId(other));
    }

    hasChildNodes() {
      return read(query.childCount, nodeId(this)).value !== 0;
    }

    cloneNode(deep = false) {
      return copyNode(this, !!deep);
    }

    isEqualNode(other) {
      const id = nodeId(this);
      requireArguments(arguments.length, 1, "isEqualNode");
      if (other === null || other === undefined) return false;
      const target = nodeId(other);
      if (id === target) return true;
      if (!id || !target) return false;
      return !!read(query.equal, id, target).value;
    }

    isSameNode(other) {
      nodeId(this);
      requireArguments(arguments.length, 1, "isSameNode");
      if (other === undefined) other = null;
      if (other !== null) nodeId(other);
      return other === this;
    }

    contains(other) {
      nodeId(this);
      requireArguments(arguments.length, 1, "contains");
      if (other === undefined) other = null;
      if (other === null) return false;
      nodeId(other);
      for (let current = other; current !== null; current = readParent(current)) {
        if (current === this) return true;
      }
      return false;
    }

    appendChild(child) {
      requireArguments(arguments.length, 1, "appendChild");
      return this.insertBefore(child, null);
    }

    insertBefore(child, before) {
      requireArguments(arguments.length, 2, "insertBefore");
      if (before === undefined) before = null;
      const parentId = nodeId(this);
      const childId = nodeId(child);
      const parentType = nodeType(this);
      const childType = nodeType(child);
      if (childId === 0 || childType === 9) {
        fail("HierarchyRequestError", "문서 노드는 자식으로 삽입할 수 없습니다");
      }
      if (before !== null) {
        nodeId(before);
        if (readParent(before) !== this) {
          fail("NotFoundError", "기준 노드가 이 부모의 자식이 아닙니다");
        }
        if (before === child) return child;
      }
      if (parentType !== 9 && parentType !== 1) {
        fail("HierarchyRequestError", "이 노드 종류에는 자식을 넣을 수 없습니다");
      }
      if (parentType === 9 && childType !== 1) {
        fail("HierarchyRequestError", "앱 문서 루트에는 Element만 넣을 수 있습니다");
      }
      for (let ancestor = this; ancestor !== null; ancestor = readParent(ancestor)) {
        if (ancestor === child) {
          fail("HierarchyRequestError", "노드를 자기 자손 아래로 옮길 수 없습니다");
        }
      }
      const operation = before === null
        ? { type: "append", parent: parentId, node: childId }
        : {
            type: "insertBefore",
            parent: parentId,
            node: childId,
            before: nodeId(before),
          };
      commit([operation], "HierarchyRequestError");
      return child;
    }

    replaceChild(child, old) {
      requireArguments(arguments.length, 2, "replaceChild");
      return replaceOne(this, child, old);
    }

    normalize() {
      normalizeChildren(nodeId(this));
    }

    removeChild(child) {
      requireArguments(arguments.length, 1, "removeChild");
      const parentId = nodeId(this);
      const childId = nodeId(child);
      if (readParent(child) !== this) {
        fail("NotFoundError", "제거할 노드가 이 부모의 자식이 아닙니다");
      }
      commit([{ type: "remove", parent: parentId, node: childId }], "NotFoundError");
      return child;
    }
  }

  class Element extends Node {
    get localName() {
      requireNodeType(this, 1, "Element");
      return read(query.elementName, nodeId(this), 1).text;
    }

    get namespaceURI() {
      requireNodeType(this, 1, "Element");
      return read(query.elementName, nodeId(this)).text || null;
    }

    get prefix() {
      requireNodeType(this, 1, "Element");
      // 현재 HostDocument 요소는 별도 접두사를 저장하지 않는다.
      return null;
    }

    get tagName() {
      requireNodeType(this, 1, "Element");
      return read(query.nodeInfo, nodeId(this)).text;
    }

    get id() {
      return getAttributeValue(this, "id") || "";
    }

    set id(value) {
      setAttributeValue(this, "id", value);
    }

    get dataset() {
      return dataMap(this);
    }

    get classList() {
      requireNodeType(this, 1, "Element");
      return tokenListFor(this, "class");
    }

    set classList(value) {
      requireNodeType(this, 1, "Element");
      Reflect.set(this.classList, "value", value);
    }

    get className() {
      return getAttributeValue(this, "class") || "";
    }

    set className(value) {
      setAttributeValue(this, "class", value);
    }

    getAttribute(name) {
      requireArguments(arguments.length, 1, "getAttribute");
      return getAttributeValue(this, name);
    }

    getAttributeNames() {
      return attributeNames(this);
    }

    hasAttributes() {
      return attributeNames(this).length !== 0;
    }

    toggleAttribute(name, force = undefined) {
      requireNodeType(this, 1, "Element");
      requireArguments(arguments.length, 1, "toggleAttribute");
      const key = attributeName(toDOMString(name));
      // 이름 변환 중의 변경도 반영하고, 이미 원하는 상태면 기존 값을 보존한다.
      const present = exactAttributeValue(this, key) !== null;
      const desired = force === undefined ? !present : !!force;
      if (desired !== present) {
        if (desired) setAttributeValue(this, key, "");
        else removeExactAttribute(this, key);
      }
      return desired;
    }

    hasAttribute(name) {
      requireArguments(arguments.length, 1, "hasAttribute");
      return getAttributeValue(this, name) !== null;
    }

    setAttribute(name, value) {
      requireArguments(arguments.length, 2, "setAttribute");
      setAttributeValue(this, name, value);
    }

    removeAttribute(name) {
      requireArguments(arguments.length, 1, "removeAttribute");
      removeAttributeValue(this, name);
    }
  }

)SPINONJS"
#include "spinon_dom_characters.inc"
R"SPINONJS(
  class Text extends CharacterData {
    get wholeText() {
      requireNodeType(this, 3, "Text");
      return adjacentText(nodeId(this));
    }

    splitText(offset) {
      requireNodeType(this, 3, "Text");
      requireArguments(arguments.length, 1, "splitText");
      // 인수 변환이 문서를 바꿀 수 있으므로 값과 위치는 변환 후에 읽는다.
      return splitData(this, offset >>> 0);
    }
  }

  const htmlElements = new WeakMap();
  class HTMLElement extends Element {
    constructor(key, id) {
      super(key, id);
      htmlElements.set(this, new.target);
    }
  }
  Object.defineProperty(HTMLElement.prototype, Symbol.toStringTag, {value: "HTMLElement", configurable: true});

  // 선택은 HTML 속성을 만들지 않는다. 렌더러가 소유한 입력에도 같은 한 건을 보낸다.
  function inputId(element) {
    requireNodeType(element, 1, "HTMLInputElement");
    const id = nodeId(element);
    if (read(query.elementName, id, 1).text !== "input" ||
        read(query.elementName, id, 0).text !== htmlNamespace) {
      throw new TypeError("HTMLInputElement 객체가 필요합니다");
    }
    return id;
  }

  function readSelection(id, part) {
    const result = read(query.selection, id, part);
    if (!result.exists) return null;
    if (part !== 2) return result.value;
    return result.value < 0 ? "backward" : result.value > 0 ? "forward" : "none";
  }

  let notifySelection;
  function positions(id) {
    return [readSelection(id, 0), readSelection(id, 1), readSelection(id, 2)];
  }

  function writeSelection(element, id, first, last, requested) {
    if (readSelection(id, 0) === null) {
      fail("InvalidStateError", "한 줄 텍스트 입력에서만 선택 범위를 지정할 수 있습니다");
    }
    // ABI의 양수 범위는 한 입력에 허용하는 최대 문자열 길이보다 크다.
    const direction = requested === "backward" || requested === "forward" ? requested : "none";
    const old = notifySelection && positions(id);
    commit([{type: "setSelectionRange", node: id, start: Math.min(first, 0x7fffffff),
      end: Math.min(last, 0x7fffffff), direction}]);
    // 실제 길이에 맞게 줄인 결과로 비교한다. 같은 요청을 다시 보내도 알림은 늘리지 않는다.
    if (old && old.some((part, i) => part !== readSelection(id, i))) notifySelection(element, true);
  }

  // 주소의 앞뒤에서는 HTML 공백만 뺀다. 인수의 문자열 변환이 끝난 시점의 종류를 쓴다.
  function inputLine(element, raw) {
    const kind = asciiLower(exactAttributeValue(element, "type") || "");
    if (kind === "number") {
      // 원문을 검사한다. +로 시작하거나 소수점으로 끝나는 값과 다른 진법은 제외한다.
      return raw[0] !== "+" && /[0-9]$/.test(raw) && !/[^0-9eE.+-]/.test(raw) &&
        Number.isFinite(+raw) ? raw : "";
    }
    const line = raw.replace(/[\r\n]/g, "");
    if (kind === "email" && exactAttributeValue(element, "multiple") !== null) {
      return line.split(",").map(trimAddress).join(",");
    }
    return kind === "url" || kind === "email" ? trimAddress(line) : line;
  }

  function trimAddress(line) {
    let start = 0, end = line.length;
    while (start < end && asciiSpace.test(line[start])) start++;
    while (end > start && asciiSpace.test(line[end - 1])) end--;
    return line.slice(start, end);
  }

  function writeInputValue(element, id, old, value, start, end, select) {
    start = Math.min(start, value.length);
    end = Math.min(end, value.length);
    // 문자열 변경이 거부되면 기존 선택도 그대로 둔다. 성공 뒤에만 알린다.
    commit([{type: "setInputValue", node: id, value: checkedText(value), start, end}]);
    if (notifySelection && (old[0] !== start || old[1] !== end || old[2] !== "none")) {
      notifySelection(element, select);
    }
  }

  function numberMode(element) {
    const kind = asciiLower(exactAttributeValue(element, "type") || "");
    if (["date", "month", "week", "time", "datetime-local", "range"].includes(kind)) {
      fail("NotSupportedError", "날짜, 시각, 범위의 숫자 변환은 지원하지 않습니다");
    }
    return kind === "number";
  }

  class HTMLInputElement extends HTMLElement {
    get value() { return read(query.inputValue, inputId(this)).text; }
    set value(value) {
      const id = inputId(this);
      const text = value === null ? "" : toDOMString(value);
      const old = positions(id);
      const current = read(query.inputValue, id);
      if (old[0] === null && !(current.value & 2)) {
        if (asciiLower(exactAttributeValue(this, "type") || "") === "file") {
          if (text !== "") fail("InvalidStateError", "파일 입력에는 빈 문자열만 지정할 수 있습니다");
          return;
        }
        return setAttributeValue(this, "value", text);
      }
      const line = inputLine(this, text);
      if (old[0] === null || (line === current.text && !(current.value & 4))) {
        // 빈 값과 같은 값도 이후 초기값 변경을 따라가지 않는다. 선택 방향은 보존한다.
        commit([{type: "preserveInputValue", node: id, value: checkedText(line)}]);
        return;
      }
      writeInputValue(this, id, old, line, line.length, line.length, false);
    }

    get valueAsNumber() {
      const id = inputId(this);
      if (!numberMode(this)) return NaN;
      const text = read(query.inputValue, id).text;
      return text === "" ? NaN : (+text || 0);
    }
    set valueAsNumber(value) {
      inputId(this);
      const number = +value;
      if (number === Infinity || number === -Infinity) throw new TypeError("무한대는 쓸 수 없습니다");
      if (!numberMode(this)) fail("InvalidStateError", "숫자를 지정할 수 없는 입력 종류입니다");
      setNumericValue.call(this, Number.isNaN(number) ? "" : String(number));
    }

    select() {
      const id = inputId(this);
      if (readSelection(id, 0) !== null) writeSelection(this, id, 0, 0x7fffffff, "none");
    }

    get selectionStart() { return readSelection(inputId(this), 0); }
    set selectionStart(value) {
      const id = inputId(this);
      const first = value >>> 0;
      writeSelection(this, id, first, Math.max(first, readSelection(id, 1)), readSelection(id, 2));
    }

    get selectionEnd() { return readSelection(inputId(this), 1); }
    set selectionEnd(value) {
      const id = inputId(this);
      const last = value >>> 0;
      writeSelection(this, id, readSelection(id, 0), last, readSelection(id, 2));
    }

    get selectionDirection() { return readSelection(inputId(this), 2); }
    set selectionDirection(value) {
      const id = inputId(this);
      const direction = toDOMString(value);
      writeSelection(this, id, readSelection(id, 0), readSelection(id, 1), direction);
    }

    setRangeText(replacement, start = undefined, end = undefined, mode = "preserve") {
      const id = inputId(this);
      if (arguments.length === 0 || arguments.length === 2) {
        throw new TypeError("교체할 문자열만 지정하거나 시작과 끝을 함께 지정하세요");
      }
      const text = toDOMString(replacement);
      if (arguments.length >= 3) {
        start = start >>> 0;
        end = end >>> 0;
        mode = toDOMString(mode);
        if (!["select", "start", "end", "preserve"].includes(mode)) {
          throw new TypeError("지원하지 않는 교체 후 선택 방식입니다");
        }
      }
      // 인수 변환이 입력값이나 선택을 바꿀 수 있다. 위치의 대소 관계는 길이 제한 전에 검사한다.
      const old = positions(id);
      if (old[0] === null) fail("InvalidStateError", "한 줄 텍스트 입력에만 범위를 지정할 수 있습니다");
      if (arguments.length === 1) [start, end] = old;
      if (start > end) fail("IndexSizeError", "범위의 시작이 끝보다 큽니다");
      const value = read(query.inputValue, id).text;
      start = Math.min(start, value.length);
      end = Math.min(end, value.length);
      // 한 줄 입력은 개행을 버리지만 위치 이동은 교체 문자열 원래 길이를 기준으로 한다.
      const line = inputLine(this, value.slice(0, start) + text + value.slice(end));
      const after = start + text.length;
      let first = start, last = after;
      if (mode === "start") last = start;
      if (mode === "end") first = after;
      if (mode === "preserve") {
        const shift = after - end;
        first = old[0] > end ? old[0] + shift : Math.min(old[0], start);
        last = old[1] > end ? old[1] + shift : old[1] > start ? after : old[1];
      }
      writeInputValue(this, id, old, line, first, last, true);
    }

    setSelectionRange(start, end, direction = "none") {
      const id = inputId(this);
      requireArguments(arguments.length, 2, "setSelectionRange");
      // 인수 변환으로 값이나 종류가 바뀔 수 있으므로 변환이 끝난 뒤 길이를 읽는다.
      writeSelection(this, id, start >>> 0, end >>> 0, toDOMString(direction));
    }
  }
  const setNumericValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
  for (const key of ["value", "valueAsNumber", "select", "setRangeText", "setSelectionRange", "selectionStart", "selectionEnd", "selectionDirection"]) {
    Object.defineProperty(HTMLInputElement.prototype, key, {enumerable: true});
  }
  Object.defineProperty(HTMLInputElement.prototype, Symbol.toStringTag,
    {value: "HTMLInputElement", configurable: true});

  function wrap(id) {
    if (id === 0) return document;
    const cached = getNodeWrapper(id);
    if (cached !== undefined) return cached;
    const info = read(query.nodeInfo, id);
    let node;
    if (info.value !== 1) node = new Text(constructionKey, id);
    else if (read(query.elementName, id).text !== htmlNamespace) node = new Element(constructionKey, id);
    else {
      // HTML에서는 nodeName의 대문자 표기만으로 원래 철자를 알 수 없다.
      const specialized = specializedNames.has(info.text);
      node = elementWrapper(specialized ? read(query.elementName, id, 1).text : "", id);
    }
    if (!registerNodeWrapper(id, node)) {
      fail("InvalidStateError", "같은 문서 노드에 다른 wrapper가 등록되어 있습니다");
    }
    return node;
  }

  // Web IDL의 요소 이름 속성은 읽기 전용이며 프로토타입에서 열거된다.
  for (const field of ["localName", "namespaceURI", "prefix"]) {
    Object.defineProperty(Element.prototype, field, {enumerable: true});
  }

  function createHtmlElement(name) {
    const id = read(query.nextId, 0).value;
    const node = elementWrapper(name, id);
    if (!registerNodeWrapper(id, node)) {
      fail("InvalidStateError", "새 요소 wrapper를 등록하지 못했습니다");
    }
    try {
      commit([{
        type: "createElement",
        id,
        namespace: htmlNamespace,
        name,
      }], "InvalidCharacterError");
    } catch (error) {
      unregisterNodeWrapper(id, node);
      throw error;
    }
    return node;
  }

  // 이전 입력에서 나가는 두 이벤트를 보낼 때는 새 입력을 아직 노출하지 않는다.
  let leavingInput = false;
  function activeInput() {
    return leavingInput ? 0 : read(query.activeInput, 0).value;
  }

  class Document extends Node {
    constructor(key) {
      super(key, 0);
    }

    importNode(node, options = false) {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      requireArguments(arguments.length, 1, "importNode");
      nodeId(node);
      // Chrome의 사전 인수는 null도 빈 사전으로 취급하며 selfOnly가 없으면 자손을 복사한다.
      let deep = !!options;
      if (options === null) {
        deep = true;
      } else if (typeof options === "object" || typeof options === "function") {
        if (options.customElementRegistry !== undefined) {
          throw new TypeError("사용자 정의 요소 레지스트리를 제공할 수 없습니다");
        }
        deep = !options.selfOnly;
      }
      return copyNode(node, deep);
    }

    adoptNode(node) {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      requireArguments(arguments.length, 1, "adoptNode");
      const id = nodeId(node);
      if (!id) fail("NotSupportedError", "문서 자체를 가져올 수 없습니다");
      // 등록된 노드는 모두 같은 문서 소유다. 이미 분리된 노드는 변경을 제출하지 않는다.
      const parent = read(query.parent, id);
      if (parent.exists) {
        commit([{ type: "remove", parent: parent.value, node: id }], "NotFoundError");
      }
      return node;
    }

    getElementById(name) {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      requireArguments(arguments.length, 1, "getElementById");
      return findId(toDOMString(name));
    }

    get activeElement() {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      const id = activeInput();
      return id ? wrap(id) : this.body || this.documentElement;
    }

    get documentElement() {
      const candidate = this.firstChild;
      return candidate !== null && candidate.nodeType === 1
        ? candidate
        : null;
    }

    get head() {
      const root = this.documentElement;
      if (root === null || root.localName !== "html") return null;
      for (let child = root.firstChild; child !== null; child = child.nextSibling) {
        if (child.nodeType === 1 && child.localName === "head") return child;
      }
      return null;
    }

    get body() {
      const root = this.documentElement;
      if (root === null || root.localName !== "html") return null;
      for (let child = root.firstChild; child !== null; child = child.nextSibling) {
        if (child.nodeType === 1 && child.localName === "body") return child;
      }
      return null;
    }

    createTextNode(data) {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      requireArguments(arguments.length, 1, "createTextNode");
      const text = checkedText(toDOMString(data));
      const id = read(query.nextId, 0).value;
      const node = new Text(constructionKey, id);
      if (!registerNodeWrapper(id, node)) {
        fail("InvalidStateError", "새 Text wrapper를 등록하지 못했습니다");
      }
      try {
        commit([{ type: "createText", id, data: text }]);
      } catch (error) {
        unregisterNodeWrapper(id, node);
        throw error;
      }
      return node;
    }
  }

)SPINONJS"
#include "spinon_dom_order.inc"
#include "spinon_dom_element_namespace.inc"
#include "spinon_dom_editing.inc"
#include "spinon_dom_children.inc"
#include "spinon_dom_clone.inc"
#include "spinon_dom_collections.inc"
#include "spinon_dom_sheets.inc"
#include "spinon_dom_image.inc"
#include "spinon_dom_html_elements.inc"
#include "spinon_dom_reflection.inc"
#include "spinon_dom_addresses.inc"
#include "spinon_dom_validity.inc"
#include "spinon_dom_rule_style.inc"
#include "spinon_dom_tokens.inc"
#include "spinon_dom_dataset.inc"
#include "spinon_dom_aria.inc"
#include "spinon_dom_attribute_namespace.inc"
#include "spinon_dom_selectors.inc"
#include "spinon_dom_layout.inc"
#include "spinon_dom_inline_style.inc"
#include "spinon_dom_events.inc"
#include "spinon_dom_observers.inc"
R"SPINONJS(
  Object.defineProperty(Text.prototype, Symbol.toStringTag, {
    value: "Text",
    configurable: true,
  });
  class HTMLDocument extends Document {}
  Object.defineProperty(HTMLDocument.prototype, Symbol.toStringTag, {
    value: "HTMLDocument",
    configurable: true,
  });
  const document = new HTMLDocument(constructionKey);
  Object.defineProperty(globalThis, "HTMLDocument", {
    configurable: true,
    value: HTMLDocument,
    writable: true,
  });
  Object.defineProperty(globalThis, "DOMException", {
    configurable: true,
    value: DOMException,
    writable: true,
  });
  Object.defineProperty(globalThis, "document", {
    configurable: false,
    enumerable: true,
    value: document,
    writable: false,
  });
  Object.defineProperty(globalThis, "Node", {
    configurable: true,
    value: Node,
    writable: true,
  });
  Object.defineProperty(globalThis, "Document", {
    configurable: true,
    value: Document,
    writable: true,
  });
  Object.defineProperty(globalThis, "HTMLElement", {
    configurable: true,
    value: HTMLElement,
    writable: true,
  });
  Object.defineProperty(globalThis, "HTMLInputElement", {
    configurable: true,
    value: HTMLInputElement,
    writable: true,
  });
  Object.defineProperty(globalThis, "Element", {
    configurable: true,
    value: Element,
    writable: true,
  });
  Object.defineProperty(globalThis, "CharacterData", {
    configurable: true,
    value: CharacterData,
    writable: true,
  });
  Object.defineProperty(globalThis, "Text", {
    configurable: true,
    value: Text,
    writable: true,
  });
  nodeIds.set(document, 0);
  installNodeEvents.observers = installObservers;
  installNodeEvents.addresses = installAddresses;
  return installNodeEvents;
})();
)SPINONJS"
