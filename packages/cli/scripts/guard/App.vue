<script setup>
import {ref} from 'vue';

const step = ref(0);
const counts = ref([0,0,0]);
function advance() {
  step.value++;
  if (step.value < 81) setTimeout(advance,50);
}
function press() {
  counts.value[step.value===0 ? 0 : step.value<81 ? 1 : 2]++;
  if (!step.value) advance();
}
</script>
<template>
  <div class="page">
    <p>터치 확인</p>
    <p>호출 {{ counts.join(' ') }}</p>
    <p>대상 {{ step }}</p>
    <button :key="step" :onClick="counts[2] ? undefined : press">{{ step===0 ? '처음' : step<81 ? '교체' : '최종' }}</button>
  </div>
</template>
