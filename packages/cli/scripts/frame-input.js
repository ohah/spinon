// check-timer.mjs가 App.vue의 script setup에 삽입하는 공통 입력이다.
setTimeout(() => {
  const order = []
  const cancelled = requestAnimationFrame(() => order.push('취소 실패'))
  cancelAnimationFrame(cancelled)
  requestAnimationFrame(first => {
    order.push('첫째')
    Promise.resolve().then(() => order.push('반응'))
    requestAnimationFrame(next => {
      status.value = order.join(',') === '첫째,반응,둘째,셋째' &&
        next > first && next <= performance.now() ? '갱신 완료' : '순서 실패'
    })
    firstStamp = first
  })
  let firstStamp
  requestAnimationFrame(stamp => {
    if (stamp === firstStamp) order.push('둘째')
    throw new Error('뒤 콜백을 막지 않는 검사용 예외')
  })
  requestAnimationFrame(() => order.push('셋째'))
}, 2400)

function save() {
  status.value = '저장됨'
  const start = performance.now()
  let last = start
  let count = 0
  function tick(stamp) {
    if (stamp - last >= 3000) {
      status.value = count && stamp - start >= 3600 ? '복귀 성공' : '조기 만료'
      return
    }
    if (stamp - start >= 2500) {
      status.value = '조기 만료'
      return
    }
    last = stamp
    count++
    requestAnimationFrame(tick)
  }
  requestAnimationFrame(tick)
}
