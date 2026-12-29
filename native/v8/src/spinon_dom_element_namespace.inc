R"SPINONJS(
  const xmlNamespace = "http://www.w3.org/XML/1998/namespace";
  const xmlnsNamespace = "http://www.w3.org/2000/xmlns/";

  function optionalName(value) {
    return value == null ? null : toDOMString(value) || null;
  }

  // 문서는 문서 요소, 텍스트는 현재의 부모 요소를 기준으로 삼는다.
  // 인수를 변환하는 동안 트리가 바뀔 수 있으므로 변환을 마친 뒤 연결을 읽는다.
  function namespaceContext(id) {
    if (id === 0) {
      const count = read(query.childCount, 0).value;
      for (let i = 0; i < count; ++i) {
        const child = read(query.childAt, 0, i).value;
        if (read(query.nodeInfo, child).value === 1) return child;
      }
      return null;
    }
    if (read(query.nodeInfo, id).value === 1) return id;
    const parent = read(query.parent, id);
    return parent.exists && parent.value !== 0 ? parent.value : null;
  }

  function locateNamespace(id, prefix) {
    let current = namespaceContext(id);
    if (current === null) return null;
    if (prefix === "xml") return xmlNamespace;
    if (prefix === "xmlns") return xmlnsNamespace;
    // 일반 setAttribute로 만든 xmlns 속성에는 선언의 효력이 없다.
    if (prefix !== null) return null;
    while (current !== null) {
      const space = read(query.elementName, current).text;
      if (space) return space;
      const parent = read(query.parent, current);
      current = parent.exists && parent.value !== 0 ? parent.value : null;
    }
    return null;
  }

  Object.assign(Node.prototype, {
    lookupNamespaceURI(prefix) {
      const id = nodeId(this);
      requireArguments(arguments.length, 1, "lookupNamespaceURI");
      return locateNamespace(id, optionalName(prefix));
    },
    lookupPrefix(namespace) {
      nodeId(this);
      requireArguments(arguments.length, 1, "lookupPrefix");
      // HostDocument에는 별도 접두사나 XMLNS 선언이 없다. 인수 변환은 생략하지 않는다.
      optionalName(namespace);
      return null;
    },
    isDefaultNamespace(namespace) {
      const id = nodeId(this);
      requireArguments(arguments.length, 1, "isDefaultNamespace");
      const space = optionalName(namespace);
      return space === locateNamespace(id, null);
    },
  });

  function creationOptions(options) {
    if (options == null) return false;
    if (typeof options !== "object" && typeof options !== "function") {
      toDOMString(options);
      return false;
    }
    if (options.customElementRegistry != null) {
      throw new TypeError("사용자 정의 요소 레지스트리를 제공할 수 없습니다");
    }
    const name = options.is;
    if (name === undefined) return false;
    toDOMString(name);
    return true;
  }

  const forbiddenNameCharacter = /[\0\t\n\f\r />]/;

  function validElementName(local) {
    return /^[A-Za-z]/.test(local)
      ? !forbiddenNameCharacter.test(local)
      : /^[:_\u0080-\uffff][A-Za-z0-9.:\u0080-\uffff_-]*$/.test(local);
  }

  function canStoreElementName(local) {
    return local.length <= 1024 && local.isWellFormed() &&
      !/[\v\u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]/.test(local);
  }

  function localPart(space, name, customized) {
    const colon = name.indexOf(":");
    const prefix = colon < 0 ? null : name.slice(0, colon);
    const local = name.slice(colon + 1);
    // 첫 콜론 앞뒤의 문법이 다르다. 이름 오류를 이름공간 오류보다 먼저 보고한다.
    if (!validElementName(local) || prefix === "" || (prefix !== null && forbiddenNameCharacter.test(prefix))) {
      fail("InvalidCharacterError", "요소의 한정 이름이 올바르지 않습니다");
    }
    const declaration = name === "xmlns" || prefix === "xmlns";
    if ((prefix !== null && space === null) ||
        (prefix === "xml" && space !== xmlNamespace) ||
        declaration !== (space === xmlnsNamespace)) {
      fail("NamespaceError", "이름공간과 접두사가 일치하지 않습니다");
    }
    // Rust의 이름 길이·유니코드 공백 한도도 노드 번호를 얻기 전에 확인한다.
    if (prefix !== null || space !== htmlNamespace || customized || !canStoreElementName(local)) {
      fail("NotSupportedError", "현재 문서에 이 요소의 이름과 이름공간을 저장할 수 없습니다");
    }
    return local;
  }

  Object.assign(Document.prototype, {
    createElement(name, options = undefined) {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      requireArguments(arguments.length, 1, "createElement");
      const rawName = toDOMString(name);
      const customized = creationOptions(options);
      // 일반 생성의 콜론은 로컬 이름에 속한다. 옵션 변환을 마친 뒤에 이름을 검사한다.
      if (rawName.length > 1024 || !validElementName(rawName)) {
        fail("InvalidCharacterError", "요소 이름이 지원 범위에 맞지 않습니다");
      }
      if (customized || !canStoreElementName(rawName)) {
        fail("NotSupportedError", "현재 문서에 이 요소의 이름과 생성 옵션을 저장할 수 없습니다");
      }
      return createHtmlElement(asciiLower(rawName));
    },

    createElementNS(namespace, qualifiedName, options = undefined) {
      if (this !== document) throw new TypeError("document 객체가 필요합니다");
      requireArguments(arguments.length, 2, "createElementNS");
      const space = optionalName(namespace);
      const name = toDOMString(qualifiedName);
      return createHtmlElement(localPart(space, name, creationOptions(options)));
    },
  });
)SPINONJS"
