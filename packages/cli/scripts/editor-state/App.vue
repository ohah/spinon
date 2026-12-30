<script setup>
import {ref,onMounted,onUnmounted} from 'vue';
import {trace} from './trace.js';
const value=ref('a'),log=ref({});
let session;
onMounted(()=>{session=trace(v=>{log.value=v;});});
onUnmounted(()=>session.close());
const handle=e=>session.handle(e);
function change(e){value.value=e.target.value;handle(e);}
</script>
<template>
  <div class="page">
    <p>Focus</p>
    <input id="a" aria-label="First" type="text" :value="value" @input="change" @focus="handle" @blur="handle"/>
    <input id="b" aria-label="Second" type="text" value="b" readonly @focus="handle" @blur="handle"/>
    <p class="subject">Match {{(log.subject||'-')}}</p><p class="ring">Ring {{(log.ring||'-')}}</p>
    <p class="inside">Within {{(log.inside||'-')}}</p><p>State {{(log.state||'-')}}</p>
  </div>
</template>
