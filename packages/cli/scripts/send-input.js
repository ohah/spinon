// Vue 앱의 같은 입력으로 생성·이동과 서버 전송을 분리해서 검사한다.
async function sendChecks(check, send, rejects, mobile) {
  const bytes = s => new TextEncoder().encode(s)
  const opts = body => ({method:'POST',body,duplex:'half'})
  const source = () => new ReadableStream({
    start(c){ c.enqueue(bytes('AB')); c.enqueue(bytes('한')); c.close() }
  })
  const create = init => new Request(origin+'/stream',init)
  const input = source()
  await rejects(() => create({method:'POST',body:input}))
  await rejects(() => create({...opts(input),duplex:'full'}))
  await rejects(() => create({...opts(input),method:'GET'}))
  await rejects(() => create({...opts(input),keepalive:true}))
  check(!input.locked)
  const request = create(opts(input))
  check(request.duplex==='half' && request.body===input && !request.bodyUsed)
  const replace = new Request(request,{body:'다른 값'})
  check(await replace.text()==='다른 값' && !input.locked && !request.bodyUsed)
  const copy = request.clone()
  check(input.locked && !request.bodyUsed && request.body!==copy.body)
  const moved = new Request(request)
  check(request.bodyUsed && request.body.locked && !moved.bodyUsed)
  await rejects(() => new Request(request))
  check(await moved.text()==='AB한' && await copy.text()==='AB한')
  const locked = source()
  const reader = locked.getReader()
  await rejects(() => create(opts(locked)))
  await reader.read()
  reader.releaseLock()
  await rejects(() => create(opts(locked)))
  if (!mobile) {
    await rejects(() => send('/web-post',opts(source())))
    return
  }
  for (const name of ['ok','abort','early','overflow','invalid']) {
    const controller = new AbortController()
    let cancelled, writer
    const reason = {name}
    const stream = new ReadableStream({
      start(c){ writer=c; c.enqueue(bytes('AB')) },
      cancel(value){cancelled=value}
    },{highWaterMark:0})
    const upload = new Request(origin+'/stream/'+name,{...opts(stream),signal:controller.signal})
    const result = fetch(upload,{credentials:'omit',redirect:'error'})
    const failed = name==='ok' ? null : rejects(() => result,name==='abort'?reason:null)
    if (name==='early') {
      await failed
      check(cancelled instanceof TypeError)
      continue
    }
    const ready = await send('/seen/'+name)
    check(ready.ok && await ready.text()==='AB' && upload.bodyUsed)
    if (name==='ok') {
      writer.enqueue(new Uint8Array())
      writer.enqueue(bytes('CDEF'))
      writer.close()
      const reply = await result
      check(reply.ok && await reply.text()==='ABCDEF' && !cancelled)
    } else {
      if (name==='abort') controller.abort(reason)
      if (name==='overflow') writer.enqueue(new Uint8Array(1048575))
      if (name==='invalid') writer.enqueue('CDEF')
      await failed
      check(name==='abort' ? cancelled===reason : cancelled instanceof TypeError)
    }
  }
}
