R"SPINONJS(
if (submitNetwork) {
  const inFlight = new Map()
  let last = 0
  const AsyncResult = Promise
  const listen = EventTarget.prototype.addEventListener
  const unlisten = EventTarget.prototype.removeEventListener
  function finish(id, meta, bytes) {
    const record = inFlight.get(id)
    if (!record) return
    inFlight.delete(id)
    try {
      unlisten.call(record.signal, 'abort', record.abort)
      if (!meta) fail()
      const info = parseJson(meta)
      const result = new Response(info.empty ? null : bytes, info)
      const state = response(result)
      fields(state.headers).guard = 'immutable'
      state.url = info.url
      state.type = 'basic'
      record.resolve(result)
    } catch (error) {
      record.reject(error)
    }
  }

  async function fetch(input, init = undefined) {
    if (!arguments.length) fail()
    const opts = options(init)
    if ((opts.credentials !== undefined && opts.credentials !== 'omit') ||
        (opts.redirect !== undefined && opts.redirect !== 'error') ||
        opts.mode === 'no-cors' || opts.keepalive) fail()
    const state = request(new Request(input, opts))
    const signal = state.signal
    if (signal.aborted) throw signal.reason
    const headers = Object.create(null)
    for (const [name, values] of fields(state.headers).map) headers[name] = values.join(', ')
    const meta = writeJson({url:state.url, method:state.method, headers})
    const body = consume(state)
    if (inFlight.size >= 8 || last >= 0xffffffff) fail()
    const id = ++last
    return new AsyncResult((resolve, reject) => {
      function abort() {
        if (!inFlight.delete(id)) return
        cancelNetwork(id)
        reject(signal.reason)
      }
      if (signal.aborted) return reject(signal.reason)
      listen.call(signal, 'abort', abort, {once:true})
      inFlight.set(id, {signal, abort, resolve, reject})
      if (!submitNetwork(id, meta, body)) finish(id, '', null)
    })
  }
  Object.defineProperty(globalThis, 'fetch', {value:fetch, writable:true, configurable:true})
  return finish
}
)SPINONJS"
