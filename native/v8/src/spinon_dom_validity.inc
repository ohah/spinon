R"SPINONJS(
  // 객체를 보관해도 실제 값은 매번 편집 중인 문서에서 다시 읽는다.
  const validityByField = new WeakMap();
  const fieldByValidity = new WeakMap();
  let notifyInvalid;

  const validationCandidate = 1, missingValue = 2, customErrorFlag = 4, typeMismatchFlag = 8;
  const underflowFlag = 16, overflowFlag = 32, stepFlag = 64;
  const validationFailures = missingValue | customErrorFlag | typeMismatchFlag |
    underflowFlag | overflowFlag | stepFlag;

  function validationState(element, kind = query.textValidity) {
    const result = read(kind, inputId(element));
    if (!result.exists) fail("NotSupportedError", "이 입력의 유효성 조건은 지원하지 않습니다");
    return result;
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
    get valueMissing() { return !!(validationState(fieldByValidity.get(this)).value & missingValue); },
    get typeMismatch() { return !!(validationState(fieldByValidity.get(this)).value & typeMismatchFlag); },
    get customError() { return !!(validationState(fieldByValidity.get(this)).value & customErrorFlag); },
    get rangeUnderflow() { return !!(validationState(fieldByValidity.get(this)).value & underflowFlag); },
    get rangeOverflow() { return !!(validationState(fieldByValidity.get(this)).value & overflowFlag); },
    get stepMismatch() { return !!(validationState(fieldByValidity.get(this)).value & stepFlag); },
    // 현재 값을 직접 대입한 숫자 입력에는 OS 편집기의 미완성 입력이 없다.
    get badInput() { validationState(fieldByValidity.get(this)); return false; },
    get valid() { return !(validationState(fieldByValidity.get(this)).value & validationFailures); },
  }));
  Object.defineProperty(globalThis, "ValidityState", {
    configurable: true, value: ValidityState, writable: true,
  });

  Object.defineProperties(HTMLInputElement.prototype, Object.getOwnPropertyDescriptors({
    get willValidate() { return !!(validationState(this).value & validationCandidate); },
    get validationMessage() {
      const result = validationState(this, query.validationMessage);
      if (!(result.value & validationCandidate)) return "";
      if (result.value & customErrorFlag) return result.text;
      if (result.value & missingValue) return "이 입력란을 작성하세요.";
      if ((result.value & underflowFlag) && (result.value & overflowFlag)) return "허용 범위를 확인하세요.";
      if (result.value & underflowFlag) return "최솟값 이상의 숫자를 입력하세요.";
      if (result.value & overflowFlag) return "최댓값 이하의 숫자를 입력하세요.";
      if (result.value & stepFlag) return "허용한 간격에 맞는 숫자를 입력하세요.";
      if (!(result.value & typeMismatchFlag)) return "";
      return asciiLower(exactAttributeValue(this, "type") || "") === "email"
        ? "이메일 주소를 입력하세요." : "URL을 입력하세요.";
    },
    setCustomValidity(error) {
      const id = inputId(this);
      requireArguments(arguments.length, 1, "setCustomValidity");
      const message = toDOMString(error);
      if (message.length > 1048576) fail("QuotaExceededError", "입력 오류가 너무 깁니다");
      commit([{type: "setCustomValidity", node: id, message}]);
    },
    get validity() {
      inputId(this);
      if (!validityByField.has(this)) {
        validityByField.set(this, new ValidityState(constructionKey, this));
      }
      return validityByField.get(this);
    },
    checkValidity() {
      // 검사에서 제외된 입력은 값이 없어도 성공한다. 처리기가 취소하거나 값을 바꿔도 이번 실패는 유지한다.
      const flags = validationState(this).value;
      if (!(flags & validationCandidate) || !(flags & validationFailures)) return true;
      if (!notifyInvalid) fail("NotSupportedError", "입력 이벤트를 사용할 수 없는 세션입니다");
      notifyInvalid(this);
      return false;
    },
  }));
)SPINONJS"
