// 같은 React 루트에서 작업을 양보하고 전환을 기다리는 중에 다른 입력을 처리한다.
import {startTransition,useRef,useState,useTransition} from 'react'
import {
  unstable_scheduleCallback as schedule, unstable_cancelCallback as cancel,
  unstable_NormalPriority as normal, unstable_UserBlockingPriority as input,
  unstable_now as now, unstable_shouldYield as shouldYield,
} from 'scheduler'

const channel=typeof MessageChannel==='function' && typeof MessagePort==='function'
const timers=typeof MessageChannel==='undefined' && typeof MessagePort==='undefined' &&
  typeof Worker==='undefined'
const clock=typeof performance.now==='function' && typeof setImmediate==='undefined'
const host=clock && channel ? '웹 채널' : clock && timers ? '모바일 타이머' : '미확인'

export default function App() {
  const [pending,begin]=useTransition()
  const [step,setStep]=useState('준비')
  const [inputCount,setInput]=useState(0)
  const [completed,setCompleted]=useState(0)
  const release=useRef(null)
  function load(){
    setStep('예약')
    const events=[]
    cancel(schedule(normal,()=>events.push('취소 오류')))
    schedule(normal,()=>{
      events.push('일반')
      const start=now()
      while(now()-start<6) { /* 고정 모듈의 양보 시점 이후를 검사한다. */ }
      if (shouldYield()) events.push('양보')
      queueMicrotask(()=>events.push('마이크로'))
      return ()=>{
        events.push('후속')
        schedule(normal,()=>{
          events.push('지연')
          if (events.join()!=='입력,일반,양보,마이크로,후속,지연') {
            setStep('실패 '+events.join())
            return
          }
          setStep('준비')
          begin(async()=>{
            await new Promise(done=>{release.current=done})
            startTransition(()=>setCompleted(value=>value+1))
          })
        },{delay:4})
      }
    })
    schedule(input,()=>events.push('입력'))
  }
  function finish(){
    const done=release.current
    release.current=null
    done()
  }
  return <div className="page">
    <p className="title">출석 기록</p>
    <p>{host}</p>
    <p>{(pending?'전환 중':step)+' 입력 '+inputCount+' 완료 '+completed}</p>
    <button onClick={load} disabled={pending || step!=='준비'}>시작</button>
    <button onClick={()=>setInput(value=>value+1)} disabled={!pending}>입력</button>
    <button onClick={finish} disabled={!pending || inputCount===completed}>완료</button>
  </div>
}
