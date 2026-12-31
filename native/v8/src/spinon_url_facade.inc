R"SPINONJS((function(transform, installAddresses) {
  'use strict';
  const stringify = String, quote = JSON.stringify, parse = JSON.parse;
  const wellFormed = Function.call.bind(String.prototype.toWellFormed);
  const escape = encodeURIComponent;
  const urls = new WeakMap(), queries = new WeakMap();
  function usv(value) {
    if (typeof value === 'symbol') throw new TypeError('문자열이 필요합니다');
    return wellFormed(stringify(value));
  }
  function required(n, count = 1) {
    if (n < count) throw new TypeError('인수가 부족합니다');
  }
  function request(op, input, extra = null) {
    return parse(transform('[' + quote(op) + ',' + quote(input) + ',' + quote(extra) + ']'));
  }
  function address(target) {
    const state = urls.get(target);
    if (!state) throw new TypeError('URL 객체가 필요합니다');
    return state;
  }
  function query(target) {
    const state = queries.get(target);
    if (!state) throw new TypeError('URLSearchParams 객체가 필요합니다');
    return state;
  }
  function pairs(search) {
    return request('params', search.startsWith('?') ? search.slice(1) : search);
  }
  function form(s) {
    return escape(s).replace(/%20|[!'()~]/g, c => c === '%20' ? '+' :
      '%' + c.charCodeAt(0).toString(16).toUpperCase());
  }
  function serialize(state) {
    return state.list.map(([k,v]) => form(k) + '=' + form(v)).join('&');
  }
  function sync(state) {
    if (!state.owner) return;
    const text = serialize(state);
    state.owner.fields = request('search', state.owner.fields[0], text ? '?' + text : '');
  }
  function initialize(init) {
    if (!init || (typeof init !== 'object' && typeof init !== 'function')) return pairs(usv(init));
    const list = [];
    const method = init[Symbol.iterator];
    if (method != null) {
      for (const item of { [Symbol.iterator]: () => Reflect.apply(method, init, []) }) {
        if (item == null || (typeof item !== 'object' && typeof item !== 'function'))
          throw new TypeError('이름과 값의 쌍이 필요합니다');
        const row = [];
        for (const entry of item) row.push(usv(entry));
        if (row.length !== 2) throw new TypeError('이름과 값의 쌍이 필요합니다');
        list.push(row);
      }
    } else {
      const record = new Map();
      for (const k of Reflect.ownKeys(init)) {
        if (Object.prototype.propertyIsEnumerable.call(init, k)) record.set(usv(k), usv(init[k]));
      }
      return [...record];
    }
    return list;
  }
  function* iterate(state, index) {
    for (let i=0; i<state.list.length; i++) {
      const pair = state.list[i];
      yield index < 0 ? [pair[0],pair[1]] : pair[index];
    }
  }
  class URLSearchParams {
    constructor(init = '') { queries.set(this, {list:initialize(init), owner:null}); }
    get size() { return query(this).list.length; }
    append(name, value) {
      const state = query(this); required(arguments.length, 2);
      const key = usv(name), text = usv(value);
      state.list.push([key,text]);
      sync(state);
    }
    delete(name, value = undefined) {
      const state = query(this); required(arguments.length);
      const key = usv(name), text = value === undefined ? undefined : usv(value);
      state.list = state.list.filter(([k,v]) => k !== key || (text !== undefined && v !== text));
      sync(state);
    }
    get(name) {
      const state = query(this); required(arguments.length);
      const key = usv(name);
      return state.list.find(([k]) => k === key)?.[1] ?? null;
    }
    getAll(name) {
      const state = query(this); required(arguments.length);
      const key = usv(name);
      return state.list.filter(([k]) => k === key).map(([,v]) => v);
    }
    has(name, value = undefined) {
      const state = query(this); required(arguments.length);
      const key = usv(name), text = value === undefined ? undefined : usv(value);
      return state.list.some(([k,v]) => k === key && (text === undefined || v === text));
    }
    set(name, value) {
      const state = query(this); required(arguments.length, 2);
      const key = usv(name), text = usv(value);
      let found = false;
      state.list = state.list.filter(pair => {
        if (pair[0] !== key) return true;
        if (found) return false;
        found = true;
        pair[1] = text;
        return true;
      });
      if (!found) state.list.push([key,text]);
      sync(state);
    }
    sort() {
      const state = query(this);
      state.list.sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0);
      sync(state);
    }
    forEach(callback, receiver = undefined) {
      const state = query(this);
      if (typeof callback !== 'function') throw new TypeError('콜백이 필요합니다');
      for (let i=0; i<state.list.length; i++) {
        const [k,v] = state.list[i];
        Reflect.apply(callback,receiver,[v,k,this]);
      }
    }
    entries() { return iterate(query(this), -1); }
    keys() { return iterate(query(this), 0); }
    values() { return iterate(query(this), 1); }
    toString() { return serialize(query(this)); }
  }
  Object.defineProperty(URLSearchParams.prototype, Symbol.iterator,
      {value:URLSearchParams.prototype.entries, configurable:true, writable:true});

  function read(input, base) {
    return request('parse', usv(input), base === undefined ? null : usv(base));
  }
  function install(target, fields) {
    if (!fields) throw new TypeError('잘못된 URL입니다');
    const params = new URLSearchParams(fields[9]);
    const state = {fields, params};
    query(params).owner = state;
    urls.set(target,state);
    return target;
  }
  class URL {
    constructor(input, base = undefined) {
      required(arguments.length);
      install(this,read(input,base));
    }
    static parse(input, base = undefined) {
      required(arguments.length);
      const fields = read(input,base);
      return fields ? install(Object.create(URL.prototype), fields) : null;
    }
    static canParse(input, base = undefined) {
      required(arguments.length);
      return !!read(input,base);
    }
    get searchParams() { return address(this).params; }
    toString() { return address(this).fields[0]; }
    toJSON() { return address(this).fields[0]; }
  }
  const names = ['href','origin','protocol','username','password','host','hostname','port',
                 'pathname','search','hash'];
  installAddresses(names, read, request, usv);
  names.forEach((name, index) => {
    Object.defineProperty(URL.prototype, name, {
      configurable:true, enumerable:true,
      get() { return address(this).fields[index]; },
      set: name === 'origin' ? undefined : function(value) {
        const state = address(this);
        const text = usv(value);
        const fields = name === 'href' ? read(text) : request(name,state.fields[0],text);
        if (!fields) throw new TypeError('잘못된 URL입니다');
        if (name === 'href' || name === 'search') query(state.params).list = pairs(fields[9]);
        state.fields = fields;
      }
    });
  });
  for (const ctor of [URL, URLSearchParams]) {
    const proto = ctor.prototype;
    for (const key of Object.getOwnPropertyNames(proto)) {
      if (key !== 'constructor') Object.defineProperty(proto, key, {enumerable:true});
    }
    Object.defineProperty(proto, Symbol.toStringTag, {value:ctor.name, configurable:true});
    Object.defineProperty(globalThis, ctor.name, {value:ctor, writable:true, configurable:true});
  }
}))SPINONJS"
