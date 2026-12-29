<script setup>
import {ref,onMounted,onUnmounted} from 'vue';
import {trace} from './trace.js';
const value=ref('a💙bc'),log=ref({script:'Waiting',detached:'-',live:'-',position:'-'});
let session;
onMounted(()=>{session=trace(v=>{log.value=v;},v=>{value.value=v;});});
onUnmounted(()=>session.close());
</script>
<template>
  <div class="page">
    <p>Notices</p>
    <input aria-label="Code" type="text" :value="value" @input="session.change($event)"/>
    <p>Groups {{log.script}}</p><p>Other {{log.detached}}</p><p>Live {{log.live}} {{log.position}}</p><p>State {{value||'-'}}</p>
  </div>
</template>
