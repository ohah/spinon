<script setup>
import {ref} from 'vue';
const active=ref(false);
</script>
<template>
  <div class="page">
    <p class="title">변수 검사</p>
    <div class="board" :style="active?{'--delta':'2em','--Delta':'32px','--ink':'#126b5b'}:null">
      <div :class="active?'flag active':'flag'"></div>
      <div id="panel" class="panel"><div class="stripe"></div></div>
    </div>
    <div class="outside"></div>
    <button @click="active=!active">{{active?'변수 제거':'변수 설정'}}</button>
  </div>
</template>
