R"SPINONJS(
  // 상수는 생성자에도 인스턴스의 prototype에도 존재한다. 이름만 남은 옛 예외는 번호를 매핑하지 않는다.
  function constant(ctor, name, value) {
    const descriptor = { value, enumerable: true, configurable: false, writable: false };
    Object.defineProperty(ctor, name, descriptor);
    Object.defineProperty(ctor.prototype, name, descriptor);
  }

  const exceptionCodes = new Map();
  [
    ["INDEX_SIZE", "IndexSizeError"],
    ["DOMSTRING_SIZE"],
    ["HIERARCHY_REQUEST", "HierarchyRequestError"],
    ["WRONG_DOCUMENT", "WrongDocumentError"],
    ["INVALID_CHARACTER", "InvalidCharacterError"],
    ["NO_DATA_ALLOWED"],
    ["NO_MODIFICATION_ALLOWED", "NoModificationAllowedError"],
    ["NOT_FOUND", "NotFoundError"],
    ["NOT_SUPPORTED", "NotSupportedError"],
    ["INUSE_ATTRIBUTE", "InUseAttributeError"],
    ["INVALID_STATE", "InvalidStateError"],
    ["SYNTAX", "SyntaxError"],
    ["INVALID_MODIFICATION", "InvalidModificationError"],
    ["NAMESPACE", "NamespaceError"],
    ["INVALID_ACCESS", "InvalidAccessError"],
    ["VALIDATION"],
    ["TYPE_MISMATCH", "TypeMismatchError"],
    ["SECURITY", "SecurityError"],
    ["NETWORK", "NetworkError"],
    ["ABORT", "AbortError"],
    ["URL_MISMATCH", "URLMismatchError"],
    ["QUOTA_EXCEEDED", "QuotaExceededError"],
    ["TIMEOUT", "TimeoutError"],
    ["INVALID_NODE_TYPE", "InvalidNodeTypeError"],
    ["DATA_CLONE", "DataCloneError"],
  ].forEach(([key, name], index) => {
    constant(DOMException, key + "_ERR", index + 1);
    if (name !== undefined) exceptionCodes.set(name, index + 1);
  });

  [
    "ELEMENT", "ATTRIBUTE", "TEXT", "CDATA_SECTION", "ENTITY_REFERENCE", "ENTITY",
    "PROCESSING_INSTRUCTION", "COMMENT", "DOCUMENT", "DOCUMENT_TYPE", "DOCUMENT_FRAGMENT", "NOTATION",
  ].forEach((key, index) => constant(Node, key + "_NODE", index + 1));

  [
    "DISCONNECTED", "PRECEDING", "FOLLOWING", "CONTAINS", "CONTAINED_BY", "IMPLEMENTATION_SPECIFIC",
  ].forEach((key, index) => constant(Node, "DOCUMENT_POSITION_" + key, 1 << index));

  // 공개 parentNode나 children을 거치지 않는다. 경로를 요청하는 동안만 숫자 ID를 보관한다.
  function treePath(id) {
    const path = [id];
    while (id !== 0) {
      const parent = read(query.parent, id);
      if (!parent.exists) break;
      id = parent.value;
      path.push(id);
    }
    return path;
  }

  function comparePosition(left, right) {
    if (left === right) return 0;
    const a = treePath(left), b = treePath(right);
    let i = a.length - 1, j = b.length - 1;
    if (a[i] !== b[j]) {
      // 한 세션에서 루트 ID는 변하지 않아 분리 트리의 호출 순서와 무관하다.
      return Node.DOCUMENT_POSITION_DISCONNECTED | Node.DOCUMENT_POSITION_IMPLEMENTATION_SPECIFIC |
        (a[i] < b[j] ? Node.DOCUMENT_POSITION_FOLLOWING : Node.DOCUMENT_POSITION_PRECEDING);
    }
    while (i >= 0 && j >= 0 && a[i] === b[j]) { --i; --j; }
    if (i < 0) return Node.DOCUMENT_POSITION_FOLLOWING | Node.DOCUMENT_POSITION_CONTAINED_BY;
    if (j < 0) return Node.DOCUMENT_POSITION_PRECEDING | Node.DOCUMENT_POSITION_CONTAINS;
    const parent = a[i + 1];
    const count = read(query.childCount, parent).value;
    for (let k = 0; k < count; ++k) {
      const child = read(query.childAt, parent, k).value;
      if (child === a[i]) return Node.DOCUMENT_POSITION_FOLLOWING;
      if (child === b[j]) return Node.DOCUMENT_POSITION_PRECEDING;
    }
    fail("InvalidStateError", "공통 부모의 자식 순서를 확인할 수 없습니다");
  }
)SPINONJS"
