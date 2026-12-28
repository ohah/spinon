R"SPINONJS(
  const dataMaps = new WeakMap();

  class DOMStringMap {
    constructor() {
      throw new TypeError("DOMStringMap은 요소의 dataset으로만 읽을 수 있습니다");
    }
  }
  Object.defineProperty(DOMStringMap.prototype, Symbol.toStringTag, {
    configurable: true, value: "DOMStringMap",
  });
  Object.defineProperty(globalThis, "DOMStringMap", {
    configurable: true, writable: true, value: DOMStringMap,
  });

  function dataKey(name) {
    return name.slice(5).replace(/-([a-z])/g, (_, c) => c.toUpperCase());
  }

  function dataAttribute(key) {
    if (/-[a-z]/.test(key)) return null;
    return "data-" + key.replace(/[A-Z]/g, c => "-" + c.toLowerCase());
  }

  function dataMap(element) {
    requireNodeType(element, 1, "Element");
    const existing = dataMaps.get(element);
    if (existing) return existing;

    function lookup(key) {
      if (typeof key !== "string") return null;
      const name = dataAttribute(key);
      if (name === null || name.length > 1024 || !/^data-[a-z0-9_.:-]*$/.test(name)) return null;
      return getAttributeValue(element, name);
    }
    function write(key, value) {
      // 문자열 변환은 이름 검증에 앞서며 재진입할 수 있다.
      const text = toDOMString(value);
      const name = dataAttribute(key);
      if (name === null) fail("SyntaxError", "dataset 키의 하이픈 다음에 소문자가 올 수 없습니다");
      setAttributeValue(element, name, text);
      return true;
    }
    const map = new Proxy(Object.create(DOMStringMap.prototype), {
      get(target, key, receiver) {
        return lookup(key) ?? Reflect.get(target, key, receiver);
      },
      has(target, key) {
        return lookup(key) !== null || Reflect.has(target, key);
      },
      set(target, key, value, receiver) {
        if (typeof key !== "string" || receiver !== map) return Reflect.set(target, key, value, receiver);
        return write(key, value);
      },
      defineProperty(target, key, descriptor) {
        if (typeof key !== "string") return Reflect.defineProperty(target, key, descriptor);
        // 가상 속성을 고정하는 요청은 프록시 불변식을 깨므로 쓰기 전에 거부한다.
        if (descriptor.configurable === false) return false;
        if ("get" in descriptor || "set" in descriptor) return true;
        return write(key, descriptor.value);
      },
      deleteProperty(target, key) {
        if (typeof key !== "string") return Reflect.deleteProperty(target, key);
        if (lookup(key) !== null) removeAttributeValue(element, dataAttribute(key));
        return true;
      },
      ownKeys(target) {
        const keys = attributeNames(element).filter(name => name.startsWith("data-") && !/[A-Z]/.test(name));
        return [...Reflect.ownKeys(target), ...keys.map(dataKey)];
      },
      getOwnPropertyDescriptor(target, key) {
        const value = lookup(key);
        if (value === null) return Reflect.getOwnPropertyDescriptor(target, key);
        return {value, configurable:true, enumerable:true, writable:true};
      },
      preventExtensions() { return false; },
    });
    dataMaps.set(element, map);
    return map;
  }
)SPINONJS"
