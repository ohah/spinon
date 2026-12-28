R"SPINONJS(
if (submitNetwork) {
  const inFlight = new Map()
  let last = 0
  const AsyncResult = Promise
  const listen = EventTarget.prototype.addEventListener
  const unlisten = EventTarget.prototype.removeEventListener
  function forget(id) {
    const record = inFlight.get(id)
    if (!record) return
    inFlight.delete(id)
    unlisten.call(record.signal, 'abort', record.abort)
    return record
  }
  function stop(id, reason) {
    const record = forget(id)
    if (!record) return
    cancelNetwork(id)
    if (record.control) record.control.error(reason)
    if (record.reject) record.reject(reason)
  }
  function finish(id, meta, bytes) {
    const record = inFlight.get(id)
    if (!record) return
    try {
      if (!meta) fail()
      if (meta === '+') {
        if (!record.control || !bytes.byteLength ||
            ++record.chunks > maxResponseChunks ||
            (record.received += bytes.byteLength) > maxResponseBytes) fail()
        record.control.enqueue(bytes)
        return
      }
      if (meta === '.') {
        if (!record.control) fail()
        record.control.close()
        forget(id)
        return
      }
      if (record.control) fail()
      const info = parseJson(meta)
      const stream = info.empty ? null : new ReadableStream({
        start(control) {
          enableLiveBytes(control)
          record.control = control
        },
        cancel() {
          if (forget(id)) cancelNetwork(id)
        },
      },{highWaterMark:0})
      const result = new Response(stream, info)
      const state = response(result)
      fields(state.headers).guard = 'immutable'
      state.url = info.url
      state.type = 'basic'
      if (info.empty) forget(id)
      record.resolve(result)
      record.resolve = record.reject = null
    } catch (error) {
      stop(id,error)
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
        stop(id,signal.reason)
      }
      if (signal.aborted) return reject(signal.reason)
      listen.call(signal, 'abort', abort, {once:true})
      inFlight.set(id, {signal, abort, resolve, reject, chunks:0, received:0})
      if (!submitNetwork(id, meta, body)) finish(id, '', null)
    })
  }
  Object.defineProperty(globalThis, 'fetch', {value:fetch, writable:true, configurable:true})
  return finish
}
)SPINONJS"
