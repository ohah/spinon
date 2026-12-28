R"SPINONJS((function(p) {
  'use strict';
  const Exception = DOMException, now = p.now.bind(p);
  const records = new WeakMap(), key = {};
  let timeline = [];
  function invalid() { throw new TypeError('구간의 이름, 시각과 수신 객체를 확인하세요'); }
  function problem(name, code) {
    const error = new Exception('세션의 사용자 구간 기록을 확인하세요', name);
    Object.defineProperty(error, 'code', {value:code,configurable:true});
    throw error;
  }
  function text(value) {
    if (typeof value === 'symbol') invalid();
    const name = String(value);
    if (name.length > 1024) problem('QuotaExceededError',22);
    return name;
  }
  // 개발 도구가 재사용하는 배열과 일반 객체를 호출 시점에 복사한다.
  const {keys,defineProperty,getPrototypeOf} = Object;
  const isArray = Array.isArray;
  function detailOf(value) {
    if (value == null) return null;
    let fields = 0, units = 0;
    const copies = new Map();
    function count(value) {
      units += value.length;
      if (units > 4096) problem('QuotaExceededError',22);
      return value;
    }
    function copy(item,depth) {
      if (item == null || typeof item === 'boolean' || typeof item === 'number') return item;
      if (typeof item === 'string') return count(item);
      if (typeof item !== 'object') problem('DataCloneError',25);
      if (copies.has(item)) return copies.get(item);
      if (depth > 32) problem('QuotaExceededError',22);
      const array = isArray(item);
      const proto = getPrototypeOf(item);
      if (!array && proto !== null && proto !== Object.prototype) problem('DataCloneError',25);
      const size = array ? item.length : 0;
      if (!Number.isInteger(size) || size < 0 || size > 128) problem('QuotaExceededError',22);
      const result = array ? new Array(size) : {};
      copies.set(item,result);
      const names = keys(item);
      fields += names.length;
      if (fields > 128) problem('QuotaExceededError',22);
      for (const name of names) {
        // __proto__도 일반 데이터 키로 복사한다.
        const part = copy(item[count(name)],depth+1);
        defineProperty(result,name,{value:part,enumerable:true,configurable:true,writable:true});
      }
      return result;
    }
    return copy(value,0);
  }
  function finite(value) {
    const n = +value;
    return Number.isFinite(n) ? n : invalid();
  }
  function time(value) {
    const n = finite(value);
    return n >= 0 ? n : invalid();
  }
  function check(target, count = 1) {
    if (target !== p || !count) invalid();
  }
  function data(target) {
    return records.get(target) || invalid();
  }
  function append(entry) {
    if (timeline.length >= 1024) problem('QuotaExceededError',22);
    const start = data(entry).startTime;
    let i = timeline.length;
    while (i && data(timeline[i-1]).startTime > start) i--;
    timeline.splice(i,0,entry);
    return entry;
  }
  function bound(value) {
    if (typeof value === 'number') return time(value);
    const name = text(value);
    // 시작 시각 순서에서 가장 뒤에 있는 동명 표시만 사용한다.
    for (let i=timeline.length-1;i>=0;--i) {
      const record = data(timeline[i]);
      if (record.entryType === 'mark' && record.name === name) return record.startTime;
    }
    problem('SyntaxError',12);
  }

  class PerformanceEntry {
    constructor(token, record) {
      if (token !== key) invalid();
      records.set(this,record);
    }
    get name() { return data(this).name; }
    get entryType() { return data(this).entryType; }
    get startTime() { return data(this).startTime; }
    get duration() { return data(this).duration; }
    toJSON() {
      const {name,entryType,startTime,duration} = data(this);
      return {name,entryType,startTime,duration};
    }
  }
  class PerformanceMark extends PerformanceEntry {
    constructor(name, options = {}) {
      if (!arguments.length) invalid();
      name = text(name);
      if (options != null && Object(options) !== options) invalid();
      const detail = detailOf(options?.detail);
      const start = options?.startTime;
      super(key,{name,entryType:'mark',startTime:start === undefined ? now() : time(start),duration:0,detail});
    }
    get detail() { return data(this).detail; }
  }
  class PerformanceMeasure extends PerformanceEntry {
    constructor(token, record) { super(token,record); }
    get detail() { return data(this).detail; }
  }

  const methods = {
    mark(name, options = {}) {
      check(this,arguments.length);
      return append(new PerformanceMark(name,options));
    },
    measure(name, options = {}, endMark = undefined) {
      check(this,arguments.length);
      name = text(name);
      let start,end,duration,detail = null;
      if (options != null && Object(options) !== options) {
        start = text(options);
      } else {
        const extra = options?.detail;
        end = options?.end;
        start = options?.start;
        duration = options?.duration;
        if (duration !== undefined) duration = finite(duration);
        const count = [start,end,duration].filter(x=>x !== undefined).length;
        if ((count || extra !== undefined) && (endMark !== undefined ||
            (start === undefined && end === undefined) || count === 3)) invalid();
        detail = detailOf(extra);
      }
      if (endMark !== undefined) end = text(endMark);
      if (end !== undefined) end = bound(end);
      if (start !== undefined) start = bound(start);
      if (end === undefined) end = duration === undefined ? now() : finite(start + duration);
      if (start === undefined) start = duration === undefined ? 0 : finite(end - duration);
      return append(new PerformanceMeasure(key,{name,entryType:'measure',startTime:start,
        duration:finite(end-start),detail}));
    },
    getEntries() { check(this); return timeline.slice(); },
    getEntriesByType(type) {
      check(this,arguments.length);
      type = text(type);
      return timeline.filter(entry=>data(entry).entryType === type);
    },
    getEntriesByName(name, type = undefined) {
      check(this,arguments.length);
      name = text(name);
      if (type !== undefined) type = text(type);
      return timeline.filter(entry=>data(entry).name === name &&
        (type === undefined || data(entry).entryType === type));
    },
    clearMarks(name = undefined) { check(this); clear('mark',name); },
    clearMeasures(name = undefined) { check(this); clear('measure',name); },
  };
  function clear(type,name) {
    if (name !== undefined) name = text(name);
    timeline = timeline.filter(entry=>data(entry).entryType !== type ||
      (name !== undefined && data(entry).name !== name));
  }
  for (const ctor of [PerformanceEntry,PerformanceMark,PerformanceMeasure]) {
    Object.defineProperty(ctor.prototype,Symbol.toStringTag,{value:ctor.name,configurable:true});
    Object.defineProperty(globalThis,ctor.name,{value:ctor,writable:true,configurable:true});
  }
  Object.assign(p,methods);
})(performance))SPINONJS"
