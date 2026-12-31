R"SPINONJS(
  // URL 설치 단계에서만 변환기를 받는다. 앱의 URL 생성자나 프로토타입을 다시 조회하지 않는다.
  function installAddresses(names, read, request, usv) {
    const anchor = htmlTypes.get("a");
    const base = "about:blank";
    function check(element) {
      if (htmlElements.get(element) !== anchor) throw new TypeError("HTMLAnchorElement 객체가 필요합니다");
    }
    function resolve(raw) {
      return raw === null ? null : read(raw, base);
    }
    function href(raw) {
      return resolve(raw)?.[0] ?? raw ?? "";
    }
    reflectAttribute(anchor.prototype, "href", {decode: href, encode: usv, requiresValue: false});
    reflectAttribute(HTMLImageElement.prototype, "src", {
      requiresValue: false, encode: usv,
      decode(raw) {
        if (!raw) return "";
        let start = 0, end = raw.length;
        while (start < end && asciiSpace.test(raw[start])) start++;
        while (end > start && asciiSpace.test(raw[end - 1])) end--;
        return href(raw.slice(start, end));
      },
    });
    const stringifier = {
      toString() {
        check(this);
        return href(exactAttributeValue(this, "href"));
      },
    };
    Object.defineProperty(anchor.prototype, "toString", Object.getOwnPropertyDescriptor(stringifier, "toString"));

    function update(element, key, value) {
      // 문자열 변환 중 href가 바뀔 수 있다. 변환 뒤에 최신 원문을 해석한다.
      const text = usv(value);
      const fields = resolve(exactAttributeValue(element, "href"));
      if (!fields) return;
      const [address,,protocol] = fields;
      const opaque = address[protocol.length] !== "/";
      if (opaque && ["host", "hostname", "port", "pathname"].includes(key)) return;
      // Chrome에서 계층이 없는 링크의 스킴 교체는 새 주소 전체를 다시 해석한다.
      const scheme = key === "protocol" && opaque && /^([a-zA-Z][a-zA-Z0-9+.-]*)(?::|$)/.exec(text);
      const next = scheme ? read(scheme[1] + ":" + address.slice(protocol.length)) : request(key, address, text);
      if (next) setAttributeValue(element, "href", next[0]);
    }
    names.forEach((key, index) => {
      if (key === "href") return;
      const pair = {
        get [key]() {
          check(this);
          const fields = resolve(exactAttributeValue(this, "href"));
          return fields ? fields[index] : key === "protocol" ? ":" : "";
        },
        set [key](value) {
          check(this);
          update(this, key, value);
        },
      };
      const descriptor = Object.getOwnPropertyDescriptor(pair, key);
      if (key === "origin") descriptor.set = undefined;
      Object.defineProperty(anchor.prototype, key, descriptor);
    });
  }
)SPINONJS"
