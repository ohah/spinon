<script setup>
import {ref,onMounted,onUnmounted} from 'vue';
import {trace} from './trace.js';
const status=ref('Loading');
let session;
onMounted(()=>{session=trace(value=>{status.value=value;});});
onUnmounted(()=>session.close());
</script>
<template>
  <div class="page"><p>Routing</p><p>{{status}}</p>
    <a id="visit" href="/news" @click="session.link($event)">Visit</a>
    <button id="back" @click="session.back($event)">Return</button>
  </div>
</template>
