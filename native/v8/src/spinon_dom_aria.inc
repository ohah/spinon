R"SPINONJS(
  // 요소 참조와 별개인 문자열 속성만 연결한다. 실제 역할과 발화는 플랫폼이 결정한다.
  const reflectedAria = [
    "role", "ariaAtomic", "ariaAutoComplete", "ariaBusy", "ariaBrailleLabel",
    "ariaBrailleRoleDescription", "ariaChecked", "ariaColCount", "ariaColIndex",
    "ariaColSpan", "ariaCurrent", "ariaDescription", "ariaDisabled", "ariaExpanded",
    "ariaHasPopup", "ariaHidden", "ariaInvalid", "ariaKeyShortcuts", "ariaLabel",
    "ariaLevel", "ariaLive", "ariaModal", "ariaMultiLine", "ariaMultiSelectable",
    "ariaOrientation", "ariaPlaceholder", "ariaPosInSet", "ariaPressed", "ariaReadOnly",
    "ariaRelevant", "ariaRequired", "ariaRoleDescription", "ariaRowCount", "ariaRowIndex",
    "ariaRowSpan", "ariaSelected", "ariaSetSize", "ariaSort", "ariaValueMax", "ariaValueMin",
    "ariaValueNow", "ariaValueText", "ariaColIndexText", "ariaRowIndexText",
  ];
  for (const property of reflectedAria) {
    const key = property === "role" ? property : "aria-" + asciiLower(property.slice(4));
    const accessors = {
      get [property]() {
        return getAttributeValue(this, key);
      },
      set [property](value) {
        requireArguments(arguments.length, 1, property);
        if (value === null || value === undefined) removeAttributeValue(this, key);
        else setAttributeValue(this, key, value);
      },
    };
    Object.defineProperty(Element.prototype, property, Object.getOwnPropertyDescriptor(accessors, property));
  }
)SPINONJS"
