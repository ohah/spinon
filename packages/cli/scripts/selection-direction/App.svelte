<script>
import {onMount} from 'svelte';
import {trace} from './trace.js';
let value=$state('abcde'),log=$state({requested:'-',observed:'-',events:'-',state:'-'});
let session;
onMount(()=>{
  session=trace(v=>{log=v;},v=>{value=v;});
  return ()=>session.close();
});
</script>
<div class="page">
  <p>Direction</p>
  <input aria-label="Code" type="text" {value} oninput={e=>session.change(e)}/>
  <p>Request {log.requested}</p><p>Later {log.observed}</p><p>Events {log.events}</p><p>State {log.state}</p>
</div>
