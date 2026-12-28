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

  function elementAt(parent, index) {
    if (index < 0 || index > 0x7fffffff) return null;
    for (const id of elementsOf(nodeId(parent))) if (index-- === 0) return wrap(id);
    return null;
  }

  function elementCount(parent) {
    let count = 0;
    for (const id of elementsOf(nodeId(parent))) count++;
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

  // ID 검색은 문서 순서대로 진행한다. 깊이에 따른 JS 재귀와 분리된 노드 등록을 피한다.
  function findId(value) {
    if (value === "") return null;
    const stack = [elementsOf(0)];
    while (stack.length) {
      const step = stack[stack.length - 1].next();
      if (step.done) {
        stack.pop();
        continue;
      }
      const id = step.value;
      if (read(query.attribute, id, 0, "id").text === value) return wrap(id);
      stack.push(elementsOf(id));
    }
    return null;
  }

  function namedChild(parent, name) {
    if (!name) return null;
    let candidate;
    for (const id of elementsOf(nodeId(parent))) {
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

  class NodeList {
    constructor() { throw new TypeError("NodeList는 직접 만들 수 없습니다"); }
    get length() {
      const items = staticItems.get(this);
      return items ? items.length : read(query.childCount, nodeId(owner(listOwners, this))).value;
    }
    item(index) {
      const items = staticItems.get(this);
      const parent = items ? null : owner(listOwners, this);
      requireArguments(arguments.length, 1, "item");
      return items ? items[index >>> 0] ?? null : childAt(parent, index >>> 0);
    }
  }

  class HTMLCollection {
    constructor() { throw new TypeError("HTMLCollection은 직접 만들 수 없습니다"); }
    get length() { return elementCount(owner(elementOwners, this)); }
    item(index) {
      const parent = owner(elementOwners, this);
      requireArguments(arguments.length, 1, "item");
      return elementAt(parent, index >>> 0);
    }
    namedItem(name) {
      const parent = owner(elementOwners, this);
      requireArguments(arguments.length, 1, "namedItem");
      return namedChild(parent, toDOMString(name));
    }
  }

  function collection(parent, elementsOnly) {
    const id = nodeId(parent);
    const cache = elementsOnly ? childCollections : nodeLists;
    let list = cache.get(parent);
    if (list) return list;
    if (elementsOnly) {
      list = indexed(Object.create(HTMLCollection.prototype),
        () => elementCount(parent), index => elementAt(parent, index), name => namedChild(parent, name),
        function *names() {
          for (const id of elementsOf(nodeId(parent))) {
            yield read(query.attribute, id, 0, "id").text;
            yield read(query.attribute, id, 0, "name").text;
          }
        });
      elementOwners.set(list, parent);
    } else {
      list = indexed(Object.create(NodeList.prototype),
        () => read(query.childCount, id).value, index => childAt(parent, index));
      listOwners.set(list, parent);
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

  for (const type of [Document, Element]) {
    function parent(value) {
      requireNodeType(value, type === Document ? 9 : 1, type.name);
      return value;
    }
    Object.defineProperties(type.prototype, Object.getOwnPropertyDescriptors({
      get children() { return collection(parent(this), true); },
      get childElementCount() { return elementCount(parent(this)); },
      get firstElementChild() { return elementAt(parent(this), 0); },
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
