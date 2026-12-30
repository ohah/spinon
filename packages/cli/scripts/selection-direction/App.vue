<script setup>
import {ref,onMounted,onUnmounted} from 'vue';
import {trace} from './trace.js';
const value=ref('abcde'),log=ref({requested:'-',observed:'-',events:'-',state:'-'});
let session;
onMounted(()=>{session=trace(v=>{log.value=v;},v=>{value.value=v;});});
onUnmounted(()=>session.close());
</script>
<template>
  <div class="page">
    <p>Direction</p>
    <input aria-label="Code" type="text" :value="value" @input="session.change($event)"/>
    <p>Request {{log.requested}}</p><p>Later {{log.observed}}</p><p>Events {{log.events}}</p><p>State {{log.state}}</p>
  </div>
</template>
