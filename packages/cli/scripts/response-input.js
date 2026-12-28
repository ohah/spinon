// 같은 입력을 브라우저와 모바일 문서 앱에서 실행한다.
async function responseChecks(check, mobile) {
  const encode=s=>new TextEncoder().encode(s)
  function stream(...chunks) {
    return new ReadableStream({start(c){ for(const data of chunks) c.enqueue(data); c.close() }})
  }
  async function rejects(run, expected=TypeError){
    let reason
    try { await run() } catch (error) { reason=error }
    check(typeof expected==='function'?reason instanceof expected:reason===expected)
  }
  let control
  const source=new ReadableStream({start(c){control=c}})
  const r=new Response(source)
  check(r.body===source && !source.locked && !r.bodyUsed)
  const reader=r.body.getReader()
  check(!r.bodyUsed && source.locked)
  await rejects(()=>new Response(source))
  const pending=reader.read()
  check(r.bodyUsed)
  control.enqueue(encode('첫째'))
  check(new TextDecoder().decode((await pending).value)==='첫째')
  control.enqueue(encode('둘째'))
  control.close()
  check(new TextDecoder().decode((await reader.read()).value)==='둘째' && (await reader.read()).done)
  reader.releaseLock()
  await rejects(()=>new Response(source))
  await rejects(()=>r.text())
  await rejects(()=>r.clone())
  const data=encode('글🍀')
  const original=stream(data.slice(0,2),data.slice(2,5),data.slice(5))
  const left=new Response(original), right=new Response(original)
  const text=left.text()
  check(original.locked && left.bodyUsed && right.bodyUsed)
  check(await text==='글🍀' && original.locked)
  await rejects(()=>right.text())
  const json=new Response(stream(encode('{"v":'),encode('3}')))
  check((await json.json()).v===3)
  const form=new Response(stream(encode('v=한'),encode('글+1')),{headers:{'content-type':'application/x-www-form-urlencoded'}})
  check((await form.formData()).get('v')==='한글 1')
  const blob=await new Response(stream(data),{headers:{'content-type':'text/plain'}}).blob()
  check(blob.type==='text/plain' && await blob.text()==='글🍀')
  check(new Uint8Array(await new Response(stream(data)).arrayBuffer()).length===7)
  await rejects(()=>new Response(stream('문자열')).text())
  await rejects(()=>new Response(stream(),{status:204}))
  const reason={error:1}
  const failed=new Response(new ReadableStream({pull(){throw reason}}))
  // Chrome 159의 일괄 읽기는 생산자의 오류를 TypeError로 바꾼다. 직접 읽기는 양쪽 모두 원본이다.
  await rejects(()=>failed.bytes(),mobile?reason:TypeError)
  const broken=new Response(new ReadableStream({pull(){throw reason}}))
  await rejects(()=>broken.body.getReader().read(),reason)
  check(failed.bodyUsed)
  const base=stream(new Uint8Array([1,2]))
  const a=new Response(base), b=a.clone()
  check(base.locked && !a.bodyUsed && !b.bodyUsed && a.body!==base)
  const bytes=(await a.body.getReader().read()).value
  bytes[0]=8
  check((await b.bytes())[0]===1)
  const pair=new Response(stream(data.slice(0,2),data.slice(2)))
  const twin=pair.clone()
  const stopped=pair.body.cancel('한쪽')
  check(await twin.text()==='글🍀')
  await stopped
  check(pair.bodyUsed && twin.bodyUsed)
  let calls=0, reasons
  const x=new Response(new ReadableStream({cancel(why){calls++;reasons=why}})), y=x.clone()
  await Promise.all([y.body.cancel('둘'),x.body.cancel('하나')])
  check(calls===1 && reasons.join()==='하나,둘')
  if(mobile) {
    const full=new Uint8Array(1048576)
    check((await new Response(stream(full)).bytes()).length===full.length)
    await rejects(()=>new Response(stream(full,new Uint8Array(1))).bytes(),RangeError)
  }
}
