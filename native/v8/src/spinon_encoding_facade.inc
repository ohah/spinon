R"SPINONJS((function(encode, open) {
  'use strict';
  const stringify = String;
  function text(value) {
    if (typeof value === 'symbol') throw new TypeError('문자열로 변환할 수 없습니다');
    return stringify(value);
  }
  function options(value) {
    if (value != null && typeof value !== 'object' && typeof value !== 'function')
      throw new TypeError('설정은 객체여야 합니다');
    return value;
  }
  class TextEncoder {
    #brand;
    get encoding() { this.#brand; return 'utf-8'; }
    encode(input = '') {
      this.#brand;
      return encode(text(input), undefined);
    }
    encodeInto(source, destination) {
      this.#brand;
      if (destination === undefined) throw new TypeError('대상이 필요합니다');
      return encode(text(source), destination);
    }
  }
  class TextDecoder {
    #decode;
    #fatal;
    #ignore;
    constructor(label = 'utf-8', opts = undefined) {
      const name = text(label);
      options(opts);
      this.#fatal = !!opts?.fatal;
      this.#ignore = !!opts?.ignoreBOM;
      this.#decode = open(name, this.#fatal | (this.#ignore << 1));
    }
    get encoding() { return this.#decode.encoding; }
    get fatal() { return this.#fatal; }
    get ignoreBOM() { return this.#ignore; }
    decode(input = undefined, opts = undefined) {
      return this.#decode(input, !!options(opts)?.stream);
    }
  }
  for (const ctor of [TextEncoder, TextDecoder]) {
    const proto = ctor.prototype;
    for (const key of Object.getOwnPropertyNames(proto)) {
      if (key !== 'constructor') Object.defineProperty(proto, key, {enumerable:true});
    }
    Object.defineProperty(proto, Symbol.toStringTag, {value:ctor.name, configurable:true});
    Object.defineProperty(globalThis, ctor.name, {value:ctor, writable:true, configurable:true});
  }
}))SPINONJS"
