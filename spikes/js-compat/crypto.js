(() => {
  const rows = [], add = (...row) => rows.push(row);
  const error = f => { try {f();} catch(e) {return [e.name,e.code,e instanceof DOMException];} return null; };
  add('global', crypto instanceof Crypto, Object.prototype.toString.call(crypto),
      crypto===globalThis.crypto, error(()=>new Crypto()));
  for (const Type of [Int8Array,Uint8Array,Uint8ClampedArray,Int16Array,Uint16Array,
                      Int32Array,Uint32Array,BigInt64Array,BigUint64Array]) {
    const guard = new Uint8Array(80).fill(23);
    const data = new Type(guard.buffer,8,64/Type.BYTES_PER_ELEMENT);
    add(Type.name,crypto.getRandomValues(data)===data,guard.slice(0,8).every(x=>x===23),
        guard.slice(72).every(x=>x===23),guard.slice(8,72).some(x=>x!==23));
  }
  for (const x of [new Uint8Array(),new Uint32Array(16384),new Uint8Array(65537),
                    new BigUint64Array(8193),new Float32Array(8),
                    new Float64Array(2),new DataView(new ArrayBuffer(4))]) {
    const err=error(()=>crypto.getRandomValues(x));
    add('boundary',x.constructor.name,x.byteLength,err,
        err ? new Uint8Array(x.buffer).every(v=>!v) : null);
  }
  add('bad',error(()=>crypto.getRandomValues()),error(()=>crypto.getRandomValues({})),
      error(()=>crypto.getRandomValues(new ArrayBuffer(4))),
      error(()=>crypto.getRandomValues.call({},new Uint8Array(1))),
      error(()=>crypto.randomUUID.call(null)));
  const values = new Set();
  let valid = true;
  for (let i=0; i<256; ++i) {
    const value = crypto.randomUUID();
    valid &&= /^[a-f0-9]{8}-[a-f0-9]{4}-4[a-f0-9]{3}-[89ab][a-f0-9]{3}-[a-f0-9]{12}$/.test(value);
    values.add(value);
  }
  add('uuid',valid,values.size);
  globalThis.cryptoCheck = JSON.stringify(rows);
})();
