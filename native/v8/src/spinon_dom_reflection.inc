R"SPINONJS(
  // 프로퍼티는 문서의 현재 속성을 읽는다. 별도 값을 보관하면 렌더러가 다시 그린 결과와 어긋난다.
  function requireHtmlElement(element) {
    if (!htmlElements.has(element)) throw new TypeError("HTMLElement 객체가 필요합니다");
  }

  function reflectAttribute(prototype, key, {
    name = asciiLower(key), boolean = false, decode = value => value ?? "",
    encode = toDOMString, requiresValue = true,
  } = {}) {
    const check = prototype === HTMLElement.prototype ? requireHtmlElement : inputId;
    const pair = {
      get [key]() {
        check(this);
        const value = exactAttributeValue(this, name);
        return boolean ? value !== null : decode(value);
      },
      set [key](value) {
        check(this);
        if (requiresValue) requireArguments(arguments.length, 1, key);
        if (!boolean) setAttributeValue(this, name, encode(value));
        else if (value) setAttributeValue(this, name, "");
        else removeAttributeValue(this, name);
      },
    };
    Object.defineProperty(prototype, key, Object.getOwnPropertyDescriptor(pair, key));
  }

  // 알 수 없는 키워드와 속성 누락의 기본값은 다를 수 있다. 읽을 때만 ASCII 소문자로 바꾼다.
  function keywords(allowed, invalid = "", missing = invalid) {
    const names = new Set(allowed.split(" "));
    return value => {
      if (value === null) return missing;
      const word = asciiLower(value);
      return names.has(word) ? word : invalid;
    };
  }

  const commonFields = HTMLElement.prototype;
  for (const key of ["title", "lang", "accessKey"]) reflectAttribute(commonFields, key);
  reflectAttribute(commonFields, "autofocus", {boolean: true});
  reflectAttribute(commonFields, "dir", {decode: keywords("ltr rtl auto"), requiresValue: false});
  reflectAttribute(commonFields, "inputMode", {decode: keywords("none text decimal numeric tel search email url")});
  reflectAttribute(commonFields, "enterKeyHint", {decode: keywords("enter done go next previous search send")});

  const inputFields = HTMLInputElement.prototype;
  for (const key of ["name", "placeholder", "accept", "alt", "dirName", "pattern", "min", "max", "step", "formTarget"]) {
    reflectAttribute(inputFields, key);
  }
  for (const key of ["readOnly", "disabled", "required", "multiple", "formNoValidate"]) {
    reflectAttribute(inputFields, key, {boolean: true});
  }
  reflectAttribute(inputFields, "defaultChecked", {name: "checked", boolean: true});
  reflectAttribute(inputFields, "type", {
    decode: keywords("hidden text search tel url email password date month week time datetime-local " +
      "number range color checkbox radio file submit image reset button", "text"),
    requiresValue: false,
  });
  reflectAttribute(inputFields, "formMethod", {decode: keywords("get post dialog", "get", ""), requiresValue: false});
  reflectAttribute(inputFields, "formEnctype", {
    decode: keywords("application/x-www-form-urlencoded multipart/form-data text/plain", "application/x-www-form-urlencoded", ""),
    requiresValue: false,
  });

  // HTML 정수 속성은 앞쪽 숫자만 읽는다. JS 대입은 먼저 Web IDL의 32비트 정수로 변환한다.
  function inputInteger(raw) {
    const match = raw && /^[\t\n\f\r ]*([+-]?[0-9]+)/.exec(raw);
    const value = match ? Number(match[1]) : -1;
    return value >= 0 && value <= 0x7fffffff ? Math.max(0, value) : -1;
  }
  for (const key of ["minLength", "maxLength"]) {
    reflectAttribute(inputFields, key, {
      requiresValue: false,
      decode: inputInteger,
      encode(value) {
        const length = value | 0;
        if (length < 0) fail("IndexSizeError", "입력 길이에 음수를 지정할 수 없습니다");
        return length;
      },
    });
  }
  reflectAttribute(inputFields, "size", {
    requiresValue: false,
    decode(raw) {
      const columns = inputInteger(raw);
      return columns > 0 ? columns : 20;
    },
    encode(value) {
      const columns = value >>> 0;
      if (!columns) fail("IndexSizeError", "입력 크기는 0보다 커야 합니다");
      return columns > 0x7fffffff ? 20 : columns;
    },
  });
)SPINONJS"
