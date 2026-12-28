<script setup>
import { ref } from 'vue'
import icon from './icon.png'

const code = ref('')
const saves = ref(0)
function reset() {
  code.value = ''
  saves.value = 0
}
</script>

<template>
  <div class="page">
    <div class="brand">
      <img alt="스피논" :src="icon">
      <p class="title">출석 기록</p>
    </div>
    <input type="text" aria-label="번호" placeholder="번호" :value="code" @input="code = $event.target.value">
    <button :disabled="!code || saves > 0" @click="saves++"><span>저장</span></button>
    <p class="status">{{ saves ? '저장 ' + saves + '회' : code ? '입력 ' + code : '기록 없음' }}</p>
    <ul><li v-if="saves"><p>참가자 {{ code }}</p></li></ul>
    <a href="#reset" @click="reset">다시 쓰기</a>
  </div>
</template>
