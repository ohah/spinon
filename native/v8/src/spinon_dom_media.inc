R"SPINONJS(
  const mediaOwners = new WeakMap();

  function parseMedia(value) {
    const input = toDOMString(value).toWellFormed();
    if (!input) return [];
    if (input.length > 1048576) fail("QuotaExceededError", "매체 조건이 너무 깁니다");
    return JSON.parse(read(query.mediaList, 0, 0, input).text);
  }

  // DOM 속성 변경 직후 분리하더라도 이전 시트에 마지막 조건을 보존한다.
  function rememberMedia(node, value) {
    const state = sheetOwners.get(styleSheets.get(node));
    if (state && currentOwner(state)) state.mediaSource = value;
  }

  function elementMedia(state) {
    const node = currentOwner(state);
    if (node) state.mediaSource = read(query.sheet, nodeId(node), 3).text;
    if (state.parsedSource !== state.mediaSource) {
      state.conditions = parseMedia(state.mediaSource);
      state.parsedSource = state.mediaSource;
    }
    return state.conditions;
  }

  function mediaFor(state, rule) {
    if (state.media) return state.media;
    const data = {state, rule, get entries() {
      return rule || state.constructed ? state.conditions : elementMedia(state);
    }};
    if (rule) state.conditions = parseMedia(state.header);
    const list = indexed(Object.create(MediaList.prototype),
      () => data.entries.length, index => data.entries[index] ?? null);
    mediaOwners.set(list, data);
    state.media = list;
    return list;
  }

  function changeMedia(data, entries) {
    const text = entries.join(", ");
    if (text.length > 1048576) fail("QuotaExceededError", "매체 목록이 너무 깁니다");
    if (data.rule) {
      changeRule(data.state, "header", text);
    } else if (data.state.constructed) {
      updateAdoption(data.state, data.state.css, data.state.disabled, entries);
    } else {
      const state = data.state;
      const node = currentOwner(state);
      if (node) {
        if (state.token.length + text.length > 1048576) fail("QuotaExceededError", "시트 조건이 너무 깁니다");
        commit([{type: "setSheetMedia", node: nodeId(node), token: state.token, media: text}]);
      }
      state.mediaSource = state.parsedSource = text;
    }
    data.state.conditions = entries;
  }

  class MediaList {
    constructor() { throw new TypeError("MediaList를 직접 만들 수 없습니다"); }
    get length() { return owner(mediaOwners, this).entries.length; }
    get mediaText() { return owner(mediaOwners, this).entries.join(", "); }
    set mediaText(value) { changeMedia(owner(mediaOwners, this), parseMedia(value === null ? "" : value)); }
    toString() { return owner(mediaOwners, this).entries.join(", "); }
    item(index) {
      const data = owner(mediaOwners, this);
      requireArguments(arguments.length, 1, "item");
      const at = index >>> 0;
      return data.entries[at] ?? null;
    }
    appendMedium(value) {
      const data = owner(mediaOwners, this);
      requireArguments(arguments.length, 1, "appendMedium");
      const list = parseMedia(value);
      if (list.length === 1 && !data.entries.includes(list[0])) changeMedia(data, [...data.entries, list[0]]);
    }
    deleteMedium(value) {
      const data = owner(mediaOwners, this);
      requireArguments(arguments.length, 1, "deleteMedium");
      const list = parseMedia(value);
      if (list.length !== 1) return;
      if (!data.entries.includes(list[0])) fail("NotFoundError", "목록에 없는 매체 조건입니다");
      changeMedia(data, data.entries.filter(entry => entry !== list[0]));
    }
  }
)SPINONJS"
