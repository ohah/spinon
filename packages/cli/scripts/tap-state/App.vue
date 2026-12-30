<script setup>
import {onMounted,onUnmounted,ref} from 'vue';
import {trace} from './trace.js';
const log=ref('Ready');
let current;
onMounted(()=>{current=trace(value=>{log.value=value;});});
onUnmounted(()=>current.close());
function hit(key){current.hit(key);}
</script>
<template>
  <div class="page">
    <p>Tap</p>
    <button id="A" @click="hit('A')">First</button>
    <button id="B" @click="hit('B')">Second</button>
    <button id="C" @click="hit('C')" disabled>Off</button>
    <p id="lamp" class="lamp">Lamp</p><p>{{log}}</p>
  </div>
</template>
