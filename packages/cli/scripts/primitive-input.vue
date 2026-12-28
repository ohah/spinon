<script setup>
import {ref} from 'vue'
import {compare} from './compare.js'

const code=ref(''), state=ref('준비')
let count=0, previous, callbacks=0
async function run(){
  state.value='검사 중'
  try {
    await compare()
    const user=code.value
    const target=new URL('../visit','https://example.org/path/base')
    target.searchParams.set('id',user)
    target.searchParams.set('label','참가 🍀')
    if (target.href!=='https://example.org/visit?id=73&label=%EC%B0%B8%EA%B0%80+%F0%9F%8D%80')
      throw Error('주소')
    const bytes=new TextEncoder().encode(target.searchParams.get('label'))
    const decoder=new TextDecoder('utf-8',{fatal:true})
    const label=decoder.decode(bytes.subarray(0,8),{stream:true})+decoder.decode(bytes.subarray(8))
    if(label!=='참가 🍀') throw Error('변환')
    const cancel=new AbortController(), removed=new AbortController()
    const signal=AbortSignal.any([cancel.signal,removed.signal])
    const reason={user}
    signal.addEventListener('abort',()=>callbacks++,{once:true})
    removed.signal.addEventListener('abort',()=>callbacks+=100,{signal:cancel.signal})
    cancel.abort(reason)
    removed.abort()
    if (signal===previous || signal.reason!==reason || callbacks!==count+1 ||
        (previous && previous.reason===reason)) throw Error('취소')
    previous=signal
    count++
    state.value='215건 통과 · '+count
  }catch(e){state.value='실패 '+e.message}
}
function reject(){
  try {
    new URL('visit','잘못된 주소')
    state.value='실패 잘못된 기준'
  }catch(e){
    state.value=e instanceof TypeError && !URL.canParse('visit') && URL.parse('visit')===null
      ? '기준 주소 거절' : '실패 상대 주소'
  }
}
</script>
<template>
  <div class="page">
    <p class="title">출석 기록</p>
    <input type="text" aria-label="번호" placeholder="번호" :value="code" @input="code=$event.target.value">
    <p>{{code?'입력 '+code:'기록 없음'}}</p>
    <p>{{state}}</p>
    <button :disabled="!code || state==='검사 중'" @click="run">검사</button>
    <button @click="reject">잘못된 주소</button>
  </div>
</template>
