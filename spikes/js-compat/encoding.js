(() => {
  const values = [];
  const add = (...args) => values.push(args);
  const error = f => {
    try { f(); } catch (e) { return e.name; }
    return 'none';
  };
  const encoder = new TextEncoder();
  const sample = '가😀\ud800x\udc00\0A';
  const bytes = encoder.encode(sample);
  add('encode', encoder.encoding, ...bytes);
  add('default', encoder.encode().length, encoder.encode(undefined).length,
      [...encoder.encode(null)], error(() => encoder.encode(Symbol())));
  for (let n = 0; n <= bytes.length + 1; ++n) {
    const buffer = new Uint8Array(n + 4).fill(90);
    const result = encoder.encodeInto(sample, buffer.subarray(2, n + 2));
    add('into', n, result.read, result.written, ...buffer);
  }
  add('types', error(() => encoder.encodeInto('a', new Uint8ClampedArray(2))),
      error(() => encoder.encodeInto('a', new Uint16Array(1))),
      error(() => TextEncoder.prototype.encode.call({}, 'a')),
      error(() => TextDecoder.prototype.decode.call({}, bytes)),
      error(() => new TextDecoder().decode('x')));
  for (const label of [' UTF8\t', 'utf-16', 'ascii', 'euc-kr', 'ks_c_5601-1987',
                       'sJiS', 'ISO-2022-JP', 'gb18030', 'big5', 'iso-8859-8-i', 'x-user-defined']) {
    const decoder = new TextDecoder(label);
    add('label', label, decoder.encoding, decoder.fatal, decoder.ignoreBOM);
  }
  for (const label of ['', 'replacement', 'iso-2022-kr', 'utf-7', 'utf-8\0', 'utf-32'])
    add('unsupported', label, error(() => new TextDecoder(label)));
  const cases = [
    ['utf-8', [239,187,191,...bytes]], ['utf-8',[0xe0,0x80,0x80,0xbf,0xc3,65,0xe2,0x82]],
    ['utf-16le', [255,254,0,172,61,216,0,222]], ['utf-16be', [254,255,172,0]],
    ['windows-1252', [0x80,0x99]], ['euc-kr',[0xc7,0xd1,0xb1,0xdb]], ['shift_jis',[130,160,130,162]],
    ['iso-2022-jp',[27,36,66,36,34,27,40,66,65]], ['gb18030',[0x81,48,0x81,48]],
    ['big5',[0xa4,0xa4]], ['x-user-defined',[0x80, 255]],
  ];
  for (const [label, data] of cases) {
    const view = new Uint8Array([99,...data,88]);
    const decoder = new TextDecoder(label);
    const reference = decoder.decode(new DataView(view.buffer, 1, data.length));
    add('whole', label, reference);
    for (let i = 0; i <= data.length; ++i) {
      const a = decoder.decode(view.subarray(1,i+1), {stream:true});
      const b = decoder.decode(view.subarray(i+1,view.length-1), {stream:true});
      const c = decoder.decode();
      if (a + b + c !== reference) throw Error('split ' + label + ' ' + i);
      add('split', label, i, a, b, c);
    }
  }
  const fatal = new TextDecoder('utf8', { fatal:true, ignoreBOM:true });
  add('fatal', fatal.fatal, fatal.ignoreBOM, fatal.decode(new Uint8Array([239,187,191,65])),
      error(() => fatal.decode(new Uint8Array([0xff]))), fatal.decode(new Uint8Array([66])),
      fatal.decode(new Uint8Array([0xe2]), {stream:true}), error(() => fatal.decode()),
      fatal.decode(new Uint8Array([67])));
  const left = new TextDecoder(), right = new TextDecoder();
  add('separate', left.decode(new Uint8Array([0xea]), {stream:true}),
      right.decode(new Uint8Array([0x80,0x80])), left.decode(new Uint8Array([0x80,0x80])));
  const retained = new TextDecoder();
  retained.decode(new Uint8Array([0xf0,0x9f]), {stream:true});
  const one = new Uint8Array([65]);
  let total = 0;
  for (let i = 0; i < 12000; ++i)
    total += new TextDecoder(i % 2 ? 'euc-kr' : 'utf-8').decode(one).charCodeAt(0);
  add('lifetime', total, retained.decode(new Uint8Array([0x98,0x80])));
  add('prototype', Object.prototype.toString.call(encoder), Object.prototype.toString.call(left),
      error(() => TextDecoder()), error(() => new TextDecoder('utf8', 1)),
      error(() => left.decode(undefined, 1)), error(() => encoder.encodeInto()),
      error(() => encoder.encodeInto(undefined, undefined)), left.decode(one.buffer));
  const from = new Uint8Array([0,255,0]).subarray(1,2);
  add('invalid-stream', error(() => fatal.decode(from, {stream:true})), fatal.decode(one));
  globalThis.encodingCheck = JSON.stringify(values);
})();
