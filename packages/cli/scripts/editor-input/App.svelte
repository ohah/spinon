<script>
import {onMount} from 'svelte';
import {trace} from './trace.js';
let value=$state(''),log=$state('Loading');
let session;
onMount(()=>{
  session=trace(v=>{log=v;},v=>{value=v;});
  return ()=>session.close();
});
</script>
<div class="page">
  <p>Editor</p>
  <input aria-label="Code" type="text" {value} oninput={e=>session.change(e)}/>
  <p>{log}</p><p>State {value||'-'}</p>
</div>
