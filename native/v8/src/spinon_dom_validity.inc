R"SPINONJS(
  // 객체를 보관해도 실제 값은 매번 편집 중인 문서에서 다시 읽는다.
  const validityByField = new WeakMap();
  const fieldByValidity = new WeakMap();
  let notifyInvalid;

  function validationFlags(element) {
    const result = read(query.textValidity, inputId(element));
    if (!result.exists) fail("NotSupportedError", "이 입력의 유효성 조건은 지원하지 않습니다");
    return result.value;
  }

  class ValidityState {
    constructor(key, element) {
      if (key !== constructionKey) throw new TypeError("ValidityState를 직접 만들 수 없습니다");
      fieldByValidity.set(this, element);
    }
  }
  Object.defineProperty(ValidityState.prototype, Symbol.toStringTag, {
    configurable: true, value: "ValidityState",
  });
  Object.defineProperties(ValidityState.prototype, Object.getOwnPropertyDescriptors({
    get valueMissing() { return !!(validationFlags(fieldByValidity.get(this)) & 2); },
    get valid() { return !(validationFlags(fieldByValidity.get(this)) & 2); },
  }));
  Object.defineProperty(globalThis, "ValidityState", {
    configurable: true, value: ValidityState, writable: true,
  });

  Object.defineProperties(HTMLInputElement.prototype, Object.getOwnPropertyDescriptors({
    get willValidate() { return !!(validationFlags(this) & 1); },
    get validity() {
      inputId(this);
      if (!validityByField.has(this)) {
        validityByField.set(this, new ValidityState(constructionKey, this));
      }
      return validityByField.get(this);
    },
    checkValidity() {
      // 검사에서 제외된 입력은 값이 없어도 성공한다. 처리기가 취소하거나 값을 바꿔도 이번 실패는 유지한다.
      if ((validationFlags(this) & 3) !== 3) return true;
      if (!notifyInvalid) fail("NotSupportedError", "입력 이벤트를 사용할 수 없는 세션입니다");
      notifyInvalid(this);
      return false;
    },
  }));
)SPINONJS"
