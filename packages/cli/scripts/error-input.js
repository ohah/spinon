// check-timer.mjs가 App.vue에 넣는 공통 입력이다. 모든 결과는 앱 안에서 비교한다.
function save() {
  const scope=globalThis, failures=[]
  const errors=['작업','시계','화면'].map(x=>new Error(x))
  const observed=[],pending=[],late=[],caught=[]
  let once=0,removed=0,recursion=0,other=0,props=0
  const check=(value,label)=>{ if(!value) failures.push(label) }
  const controller=new AbortController()
  const discarded=()=>{removed++}
  scope.addEventListener('error',discarded,{signal:controller.signal})
  controller.abort()
  scope.addEventListener('error',discarded)
  scope.removeEventListener('error',discarded)
  scope.addEventListener('error',()=>{once++},{once:true})
  scope.addEventListener('error',function(e){
    const i=errors.indexOf(e.error)
    check(i>=0 && e instanceof ErrorEvent && e.message.includes(errors[i].message),'원본')
    check(this===scope && e.currentTarget===scope && e.target===scope && e.isTrusted,'대상')
    check(e.cancelable && !e.defaultPrevented,'취소 전')
    e.preventDefault()
    check(e.defaultPrevented,'취소 후')
    observed.push(i)
    if (!recursion++) throw Error('중첩 예외')
  })
  scope.onerror=function(message,file,line,column,value){
    check(this===scope && errors.includes(value) && typeof message==='string','속성')
    props++
  }
  const reason={name:'거절'}
  let first,second,again
  scope.addEventListener('unhandledrejection',function(e){
    check(e instanceof PromiseRejectionEvent && e.isTrusted && this===scope &&
      e.reason===reason && e.currentTarget===scope && e.target===scope,'거절')
    e.preventDefault()
    check(e.defaultPrevented && e.cancelable,'거절 취소')
    if (e.promise===first) {
      pending.push(1)
      first.catch(()=>caught.push(1))
      again=Promise.reject(reason)
    } else if (e.promise===second) {
      pending.push(2)
      setTimeout(()=>second.catch(()=>caught.push(2)),10)
    } else if (e.promise===again) {
      pending.push(3)
      again.catch(()=>caught.push(3))
    } else other++
  })
  scope.onrejectionhandled=e=>{
    check(e instanceof PromiseRejectionEvent && e.promise===second && e.reason===reason,'지연')
    e.preventDefault()
    check(!e.cancelable && !e.defaultPrevented && e.isTrusted,'취소 불가')
    late.push(2)
  }
  Promise.reject(reason).catch(()=>{})
  const same=Promise.reject(reason)
  queueMicrotask(()=>same.catch(()=>{}))
  first=Promise.reject(reason)
  second=Promise.reject(reason)
  queueMicrotask(()=>{throw errors[0]})
  setTimeout(()=>{throw errors[1]},0)
  requestAnimationFrame(()=>{throw errors[2]})
  setTimeout(()=>{
    check(observed.sort().join('')==='012' && props===3,'예외 '+observed.length+' '+props)
    check(once===1 && !removed && recursion===3,'리스너')
    check(pending.join('')==='123' && !other,'순서 '+pending.join(''))
    check(late.join('')==='2' && caught.sort().join('')==='123','후속 '+late.length)
    status.value=failures.length ? '실패 '+failures[0] : '오류 처리 성공'
  },1000)
  status.value='확인 중'
}
