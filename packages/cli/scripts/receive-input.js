// 서버는 독자가 앞의 두 바이트를 읽은 사실을 확인해야만 나머지 바이트를 보낸다.
async function receiveChecks(check, send, mobile) {
  async function expect(p, reason) {
    let caught
    try {await p} catch(e){caught=e}
    check(reason ? caught===reason : caught instanceof TypeError)
  }
  for (const mode of ['fixed','chunked']){
    const response=await send('/first/'+mode)
    check(response.status===200 && !response.bodyUsed)
    const copy=response.clone()
    const byob=mode==='chunked'
    const reader=byob?response.body.getReader({mode:'byob'}):response.body.getReader()
    const head=[]
    while(head.length<2){
      const r=byob ? await reader.read(new Uint8Array(2),{min:2}) : await reader.read()
      if(r.done) break
      head.push(...r.value)
    }
    check(head.join()==='65,66' && response.bodyUsed)
    const ack=await send('/ack/'+mode)
    check(ack.status===204)
    const tail=[]
    while(true){
      const r=byob ? await reader.read(new Uint8Array(3)) : await reader.read()
      if(r.done) break
      tail.push(...r.value)
    }
    check(tail.join()==='67,68,69,70')
    check(await copy.text()==='ABCDEF')
  }
  for (const mode of ['abort','cancel','broken']){
    const controller=new AbortController()
    const r=await send('/first/'+mode,{signal:controller.signal})
    const reader=r.body.getReader({mode:'byob'})
    const first=await reader.read(new Uint8Array(2),{min:2})
    check(!first.done && first.value.join()==='65,66')
    const job=reader.read(new Uint8Array(2))
    const reason=new DOMException('취소','AbortError')
    if (mode==='abort') {
      controller.abort(reason)
      await expect(job,reason)
    } else if (mode==='cancel') {
      await reader.cancel(reason)
      check((await job).done)
    } else {
      const failed=expect(job)
      const ack=await send('/ack/broken')
      check(ack.status===204)
      await failed
    }
  }
  if (mobile) {
    const huge=await send('/unknown-size')
    check(huge.ok)
    await expect(huge.bytes())
  }
}
