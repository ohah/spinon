R"SPINONJS(
  // 프로퍼티는 문서의 현재 속성을 읽는다. 별도 값을 보관하면 렌더러가 다시 그린 결과와 어긋난다.
  function reflectAttribute(prototype, key, {
    name = asciiLower(key), boolean = false, decode = value => value ?? "",
    encode = toDOMString, requiresValue = true, removeOnNull = false,
  } = {}) {
    const type = prototype.constructor;
    function check(element) {
      // 호출 시점의 프로토타입과 별개로 생성 때 등록한 실제 타입을 검사한다.
      const actual = htmlElements.get(element);
      if (!actual || (type !== HTMLElement && type !== actual)) {
        throw new TypeError(`${type.name} 객체가 필요합니다`);
      }
    }
    const pair = {
      get [key]() {
        check(this);
        const value = exactAttributeValue(this, name);
        return boolean ? value !== null : decode(value, this);
      },
      set [key](value) {
        check(this);
        if (requiresValue) requireArguments(arguments.length, 1, key);
        if (removeOnNull && value == null) removeAttributeValue(this, name);
        else if (!boolean) setAttributeValue(this, name, encode(value));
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
  reflectAttribute(inputFields, "defaultValue", {name: "value"});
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
  // 여러 요소가 같은 프로퍼티 이름을 사용해도 각 요소의 변환 규칙을 따른다.
  reflectAttribute(htmlTypes.get("fieldset").prototype, "disabled", {boolean: true});

  const buttonFields = htmlTypes.get("button").prototype;
  for (const key of ["name", "value", "formTarget"]) reflectAttribute(buttonFields, key);
  for (const key of ["disabled", "formNoValidate"]) reflectAttribute(buttonFields, key, {boolean: true});
  reflectAttribute(buttonFields, "type", {
    requiresValue: false,
    decode(value, element) {
      const kind = asciiLower(value ?? "");
      if (kind === "button" || kind === "reset" || kind === "submit") return kind;
      // 자동 종류일 때만 명령을 지정한 버튼과 일반 제출 버튼을 구분한다.
      return exactAttributeValue(element, "command") !== null ||
        exactAttributeValue(element, "commandfor") !== null ? "button" : "submit";
    },
  });
  reflectAttribute(buttonFields, "popoverTargetAction", {decode: keywords("show hide toggle", "toggle")});

  const linkFields = htmlTypes.get("a").prototype;
  for (const key of ["target", "download", "rel", "hreflang", "type", "coords", "name", "rev", "shape", "charset"]) {
    reflectAttribute(linkFields, key);
  }
  reflectAttribute(linkFields, "ping", {requiresValue: false, encode: value => toDOMString(value).toWellFormed()});

  const imageFields = HTMLImageElement.prototype;
  for (const key of ["useMap", "sizes", "srcset", "name", "align"]) reflectAttribute(imageFields, key);
  reflectAttribute(imageFields, "isMap", {boolean: true});
  reflectAttribute(imageFields, "border", {encode: value => value === null ? "" : toDOMString(value)});
  reflectAttribute(imageFields, "crossOrigin", {
    removeOnNull: true, decode: keywords("anonymous use-credentials", "anonymous", null),
  });
  reflectAttribute(imageFields, "decoding", {decode: keywords("sync async auto", "auto")});
  reflectAttribute(imageFields, "loading", {decode: keywords("lazy eager", "auto")});
  reflectAttribute(imageFields, "fetchPriority", {decode: keywords("high low auto", "auto")});
  for (const fields of [imageFields, linkFields]) {
    reflectAttribute(fields, "referrerPolicy", {
      decode: keywords("no-referrer no-referrer-when-downgrade origin origin-when-cross-origin " +
        "same-origin strict-origin strict-origin-when-cross-origin unsafe-url"),
    });
  }
  for (const name of ["div", "p"]) reflectAttribute(htmlTypes.get(name).prototype, "align");
  const listFields = htmlTypes.get("ul").prototype;
  const itemFields = htmlTypes.get("li").prototype;
  reflectAttribute(listFields, "compact", {boolean: true});
  reflectAttribute(listFields, "type");
  reflectAttribute(itemFields, "type");
  reflectAttribute(itemFields, "value", {
    requiresValue: false, encode: value => value | 0,
    decode: raw => htmlInteger(raw, -0x80000000, 0),
  });
  for (const key of ["hspace", "vspace"]) {
    reflectAttribute(imageFields, key, {
      requiresValue: false,
      decode: raw => htmlInteger(raw, 0, 0),
      encode(value) {
        const size = value >>> 0;
        return size <= 0x7fffffff ? size : 0;
      },
    });
  }
  for (const fields of [buttonFields, inputFields]) {
    reflectAttribute(fields, "formMethod", {decode: keywords("get post dialog", "get", ""), requiresValue: false});
    reflectAttribute(fields, "formEnctype", {
      decode: keywords("application/x-www-form-urlencoded multipart/form-data text/plain", "application/x-www-form-urlencoded", ""),
      requiresValue: false,
    });
  }

  // HTML 정수 속성은 앞쪽 숫자만 읽는다. JS 대입은 먼저 Web IDL의 32비트 정수로 변환한다.
  function htmlInteger(raw, minimum, fallback) {
    const match = raw && /^[\t\n\f\r ]*([+-]?[0-9]+)/.exec(raw);
    if (!match) return fallback;
    const value = Number(match[1]);
    return value >= minimum && value <= 0x7fffffff ? value || 0 : fallback;
  }
  const inputInteger = raw => htmlInteger(raw, 0, -1);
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
