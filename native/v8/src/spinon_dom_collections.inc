R"SPINONJS(
  // 소유 노드와 목록의 연결은 WeakMap에만 둔다. 목록을 보관하는 동안에만 부모를 붙잡는다.
  const nodeLists = new WeakMap();
  const childCollections = new WeakMap();
  const listOwners = new WeakMap();
  const staticItems = new WeakMap();
  const elementOwners = new WeakMap();

  function childAt(parent, index) {
    if (index < 0 || index > 0x7fffffff) return null;
    const result = read(query.childAt, nodeId(parent), index);
    return result.exists ? wrap(result.value) : null;
  }

  function *elementsOf(id) {
    const length = read(query.childCount, id).value;
    for (let i = 0; i < length; i++) {
      const child = read(query.childAt, id, i);
      if (child.exists && read(query.nodeInfo, child.value).value === 1) yield child.value;
    }
  }

  function elementAt(source, index) {
    if (index < 0 || index > 0x7fffffff) return null;
    for (const id of listedElements(source)) if (index-- === 0) return wrap(id);
    return null;
  }

  function elementCount(source) {
    let count = 0;
    for (const id of listedElements(source)) count++;
    return count;
  }

  function sibling(node, forward, elementsOnly) {
    const parent = readParent(node);
    if (parent === null) return null;
    const current = nodeId(node);
    const id = nodeId(parent);
    const length = read(query.childCount, id).value;
    let previous, found = false;
    for (let i = 0; i < length; i++) {
      const child = read(query.childAt, id, i).value;
      if (child === current) {
        if (!forward) return previous === undefined ? null : wrap(previous);
        found = true;
      } else if (!elementsOnly || read(query.nodeInfo, child).value === 1) {
        if (found) return wrap(child);
        previous = child;
      }
    }
    return null;
  }

  // 자손은 문서 순서대로 순회한다. 결과를 실제로 읽을 때만 wrapper를 만든다.
  function *descendantIds(root) {
    const stack = [elementsOf(root)];
    while (stack.length) {
      const step = stack[stack.length - 1].next();
      if (step.done) {
        stack.pop();
        continue;
      }
      const id = step.value;
      yield id;
      stack.push(elementsOf(id));
    }
  }

  function *listedElements({parent, matches}) {
    const root = nodeId(parent);
    if (!matches) yield* elementsOf(root);
    else for (const id of descendantIds(root)) if (matches(id)) yield id;
  }

  function findId(value) {
    if (value === "") return null;
    for (const id of descendantIds(0)) {
      if (read(query.attribute, id, 0, "id").text === value) return wrap(id);
    }
    return null;
  }

  function namedChild(source, name) {
    if (!name) return null;
    let candidate;
    for (const id of listedElements(source)) {
      // Chrome 159는 같은 이름의 name보다 id를 우선한다.
      if (read(query.attribute, id, 0, "id").text === name) return wrap(id);
      if (candidate === undefined && read(query.attribute, id, 0, "name").text === name) candidate = id;
    }
    return candidate === undefined ? null : wrap(candidate);
  }

  function owner(owners, list) {
    const parent = owners.get(list);
    if (!parent) throw new TypeError("다른 종류의 목록입니다");
    return parent;
  }

  function indexKey(key) {
    if (typeof key !== "string" || !key.length || key.length > 10) return false;
    const number = Number(key);
    return (number >>> 0) === number && number < 0xffffffff && String(number) === key;
  }

  // 실제 자식의 순번을 객체에 저장하지 않는다. 조회와 열거 때 현재 문서에 다시 묻는다.
  function indexed(target, length, item, named, names) {
    function property(key) {
      if (indexKey(key)) return item(Number(key));
      if (named && typeof key === "string" && !Reflect.has(target, key)) return named(key);
      return null;
    }
    return new Proxy(target, {
      get(target, key, receiver) {
        return property(key) ?? Reflect.get(target, key, receiver);
      },
      has(target, key) {
        return property(key) !== null || Reflect.has(target, key);
      },
      getOwnPropertyDescriptor(target, key) {
        const value = property(key);
        return value === null ? Reflect.getOwnPropertyDescriptor(target, key) :
          {value, writable: false, enumerable: indexKey(key), configurable: true};
      },
      ownKeys(target) {
        const keys = new Set();
        const count = length();
        for (let i = 0; i < count; i++) keys.add(String(i));
        if (names) {
          for (const name of names()) {
            if (name && !indexKey(name) && !Reflect.has(target, name)) keys.add(name);
          }
        }
        for (const key of Reflect.ownKeys(target)) keys.add(key);
        return Array.from(keys);
      },
      set(target, key, value, receiver) {
        if (indexKey(key) || property(key) !== null) return true;
        return Reflect.set(target, key, value, receiver);
      },
      defineProperty(target, key, descriptor) {
        if (indexKey(key) || property(key) !== null) return descriptor.configurable !== false;
        return Reflect.defineProperty(target, key, descriptor);
      },
      deleteProperty(target, key) {
        return property(key) === null && Reflect.deleteProperty(target, key);
      },
      preventExtensions() { return false; },
    });
  }

  function liveNodes(length, item) {
    const list = indexed(Object.create(NodeList.prototype), length, item);
    listOwners.set(list, {length, item});
    return list;
  }

  class NodeList {
    constructor() { throw new TypeError("NodeList는 직접 만들 수 없습니다"); }
    get length() {
      const items = staticItems.get(this);
      return items ? items.length : owner(listOwners, this).length();
    }
    item(index) {
      const items = staticItems.get(this);
      const source = items ? null : owner(listOwners, this);
      requireArguments(arguments.length, 1, "item");
      return items ? items[index >>> 0] ?? null : source.item(index >>> 0);
    }
  }

  class HTMLCollection {
    constructor() { throw new TypeError("HTMLCollection은 직접 만들 수 없습니다"); }
    get length() { return elementCount(owner(elementOwners, this)); }
    item(index) {
      const source = owner(elementOwners, this);
      requireArguments(arguments.length, 1, "item");
      return elementAt(source, index >>> 0);
    }
    namedItem(name) {
      const source = owner(elementOwners, this);
      requireArguments(arguments.length, 1, "namedItem");
      return namedChild(source, toDOMString(name));
    }
  }

  function elementList(parent, matches) {
    const source = {parent, matches};
    const list = indexed(Object.create(HTMLCollection.prototype),
      () => elementCount(source), index => elementAt(source, index), name => namedChild(source, name),
      function *names() {
        for (const id of listedElements(source)) {
          yield read(query.attribute, id, 0, "id").text;
          yield read(query.attribute, id, 0, "name").text;
        }
      });
    elementOwners.set(list, source);
    return list;
  }

  function tagFilter(name) {
    if (name === "*") return () => true;
    const tag = asciiLower(name);
    // HTML 문서에서는 검색어만 소문자로 바꾼다. 저장한 로컬 이름은 그대로 비교한다.
    return id => read(query.elementName, id, 1).text ===
      (read(query.elementName, id).text === htmlNamespace ? tag : name);
  }

  function classesFilter(name) {
    const required = classTokens(name);
    if (!required.size) return () => false;
    return id => {
      const actual = classTokens(read(query.attribute, id, 0, "class").text);
      for (const token of required) if (!actual.has(token)) return false;
      return true;
    };
  }

  // 긴 수명의 문서가 서로 다른 검색의 목록을 붙잡지 않도록 한다.
  const searches = new WeakMap();
  const releaseSearch = new FinalizationRegistry(({owner, key, ref}) => {
    const cache = owner.deref();
    if (cache && cache.get(key) === ref) cache.delete(key);
  });
  function searchList(parent, name, kind, namespace = null) {
    let cache = searches.get(parent);
    if (!cache) searches.set(parent, cache = new Map());
    // 일치 조건이 같더라도 철자나 공백이 다른 요청은 별도 목록이다.
    // 이름에 구분 문자가 들어가도 서로 다른 두 인자가 같은 키가 되지 않게 한다.
    const key = kind === "s" ? "s" + (namespace === null ? "-" : namespace.length) + ":" +
      (namespace ?? "") + name : kind + name;
    const existing = cache.get(key)?.deref();
    if (existing) return existing;
    let list;
    if (kind === "n") {
      // name이 없는 노드와 name=""를 구별한다. HTMLCollection의 id 조회는 제공하지 않는다.
      const source = {parent, matches(id) {
        const attr = read(query.attribute, id, 0, "name");
        return attr.exists && attr.text === name;
      }};
      list = liveNodes(() => elementCount(source), index => elementAt(source, index));
    } else if (kind === "s") {
      list = elementList(parent, id =>
        (namespace === "*" || (read(query.elementName, id).text || null) === namespace) &&
        (name === "*" || read(query.elementName, id, 1).text === name));
    } else {
      list = elementList(parent, kind === "c" ? classesFilter(name) : tagFilter(name));
    }
    const ref = new WeakRef(list);
    cache.set(key, ref);
    releaseSearch.register(list, {owner: new WeakRef(cache), key, ref});
    return list;
  }

  function collection(parent, elementsOnly) {
    const id = nodeId(parent);
    const cache = elementsOnly ? childCollections : nodeLists;
    let list = cache.get(parent);
    if (list) return list;
    if (elementsOnly) {
      list = elementList(parent);
    } else {
      list = liveNodes(() => read(query.childCount, id).value, index => childAt(parent, index));
    }
    cache.set(parent, list);
    return list;
  }

  function installCollection(type, methods) {
    for (const name of methods) {
      Object.defineProperty(type.prototype, name,
        {value: Array.prototype[name], writable: true, enumerable: true, configurable: true});
    }
    Object.defineProperty(type.prototype, Symbol.iterator,
      {value: Array.prototype.values, writable: true, configurable: true});
    Object.defineProperty(type.prototype, Symbol.toStringTag, {value: type.name, configurable: true});
    Object.defineProperty(globalThis, type.name, {value: type, writable: true, configurable: true});
  }
  installCollection(NodeList, ["entries", "forEach", "keys", "values"]);
  installCollection(HTMLCollection, []);

  Object.defineProperties(Document.prototype, Object.getOwnPropertyDescriptors({
    getElementsByName(name) {
      requireNodeType(this, 9, "Document");
      requireArguments(arguments.length, 1, "getElementsByName");
      return searchList(this, toDOMString(name), "n");
    },
  }));

  for (const type of [Document, Element]) {
    function parent(value) {
      requireNodeType(value, type === Document ? 9 : 1, type.name);
      return value;
    }
    Object.defineProperties(type.prototype, Object.getOwnPropertyDescriptors({
      getElementsByTagName(name) {
        parent(this);
        requireArguments(arguments.length, 1, "getElementsByTagName");
        return searchList(this, toDOMString(name), "t");
      },
      getElementsByTagNameNS(namespace, localName) {
        parent(this);
        requireArguments(arguments.length, 2, "getElementsByTagNameNS");
        const space = namespace == null ? null : toDOMString(namespace) || null;
        return searchList(this, toDOMString(localName), "s", space);
      },
      getElementsByClassName(names) {
        parent(this);
        requireArguments(arguments.length, 1, "getElementsByClassName");
        return searchList(this, toDOMString(names), "c");
      },
      get children() { return collection(parent(this), true); },
      get childElementCount() { return elementCount({parent: parent(this)}); },
      get firstElementChild() { return elementAt({parent: parent(this)}, 0); },
      get lastElementChild() {
        let last;
        for (const id of elementsOf(nodeId(parent(this)))) last = id;
        return last === undefined ? null : wrap(last);
      },
    }));
  }
  for (const type of [Element, Text]) {
    function adjacent(value, forward) {
      requireNodeType(value, type === Element ? 1 : 3, type.name);
      return sibling(value, forward, true);
    }
    Object.defineProperties(type.prototype, Object.getOwnPropertyDescriptors({
      get previousElementSibling() { return adjacent(this, false); },
      get nextElementSibling() { return adjacent(this, true); },
    }));
  }
)SPINONJS"
