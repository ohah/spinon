<script>
import {onMount} from 'svelte';
import {trace} from './trace.js';
let log=$state('Ready');
let current;
onMount(()=>{
  current=trace(value=>{log=value;});
  return ()=>current.close();
});
function hit(key){current.hit(key);}
</script>
<div class="page">
  <p>Tap</p>
  <button id="A" onclick={()=>hit('A')}>First</button>
  <button id="B" onclick={()=>hit('B')}>Second</button>
  <button id="C" onclick={()=>hit('C')} disabled>Off</button>
  <p id="lamp" class="lamp">Lamp</p><p>{log}</p>
</div>
