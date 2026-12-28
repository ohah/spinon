// 검사기가 Vue 컴포넌트에 넣는다. 경로별 결과를 실제 화면으로 전달한다.
async function run() {
  status.value = '전송 중'
  let checked = 0
  function check(condition) {
    if (!condition) throw new Error('비교 실패')
    checked++
  }
  const options = {redirect:'error', credentials:'omit'}
  const send = (path, init) => fetch(origin + path, {...options, ...init})
  async function rejects(job, reason) {
    let caught
    try { await job() } catch (error) { caught = error }
    check(reason ? caught === reason : caught instanceof TypeError)
  }
  try {
    const response = await send('/hello#test')
    check(response.ok && response.status === 200 && response.url === origin + '/hello')
    check(response.headers.get('x-label') === 'ok' && !response.headers.has('set-cookie'))
    await rejects(() => response.headers.set('x-test', 'no'))
    const copy = response.clone()
    check(await response.text() === '스피논' && response.bodyUsed)
    await rejects(() => response.text())
    check(await copy.text() === '스피논')
    const head = await send('/head', {method:'HEAD'})
    details.value = 'HEAD ' + (head.body === null ? 'null' : head.body.constructor.name)
    check(await head.text() === '')
    const bytes = new Uint8Array([0, 1, 127, 255])
    const post = new Request(origin + '/post', {...options, method:'POST',body:bytes})
    const echo = await fetch(post, options)
    check(post.bodyUsed && String(await echo.bytes()) === '0,1,127,255')
    const missing = await send('/missing')
    check(!missing.ok && missing.status === 404 && await missing.text() === '없음')
    const empty = await send('/empty')
    details.value += ' 204 ' + (empty.body === null ? 'null' : empty.body.constructor.name)
    check(empty.status === 204 && await empty.text() === '')
    await rejects(() => send('/redirect'))
    await rejects(async () => (await send('/broken',{method:'POST'})).text())
    const before = new AbortController(), after = new AbortController()
    const reason = {cancelled:true}
    before.abort(reason)
    await rejects(() => send('/never', {signal:before.signal}), reason)
    const waiting = send('/wait', {signal:after.signal})
    setTimeout(() => after.abort(reason), 350)
    await rejects(() => waiting, reason)
    if (mobile) {
      await rejects(() => fetch(foreign + '/forbidden', options))
      await rejects(() => send('/forbidden', {method:'PUT'}))
      await rejects(() => send('/forbidden', {headers:{authorization:'blocked'}}))
      await rejects(() => send('/oversize'))
      const pending = Array.from({length:8}, () => send('/batch'))
      await rejects(() => send('/forbidden'))
      check((await Promise.all(pending)).every(item => item.status === 204))
    }
    check(await (await send('/end')).text() === '끝')
    await byteChecks(check, send, mobile)
    await responseChecks(check, mobile)
    await receiveChecks(check, send, mobile)
    await sendChecks(check, send, rejects, mobile)
    status.value = '완료 ' + checked
  } catch (error) {
    status.value = '실패 ' + checked + ' ' + error.name
  }
}

async function resume() {
  status.value = '보류 중'
  const start = performance.now()
  const reply = await fetch(origin + '/resume', {credentials:'omit', redirect:'error'})
  status.value = (await reply.text())==='복귀' && performance.now()-start>=3600 ? '복귀 성공' : '조기 전달'
}
