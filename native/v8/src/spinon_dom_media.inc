R"SPINONJS(
  const mediaOwners = new WeakMap();

  function parseMedia(value) {
    const input = toDOMString(value).toWellFormed();
    if (!input) return [];
    if (input.length > 1048576) fail("QuotaExceededError", "매체 조건이 너무 깁니다");
    return JSON.parse(read(query.mediaList, 0, 0, input).text);
  }

  function mediaFor(state, rule) {
    if (state.media) return state.media;
    const data = {state, rule, entries: rule ? parseMedia(state.header) : state.conditions};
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
    } else {
      updateAdoption(data.state, data.state.css, data.state.disabled, entries);
      data.state.conditions = entries;
    }
    data.entries = entries;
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
