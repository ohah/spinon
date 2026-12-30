<script>
import {onMount} from 'svelte';
import {trace} from './trace.js';
let value=$state('a'),log=$state({});
let session;
onMount(()=>{
  session=trace(v=>{log=v;});
  return ()=>session.close();
});
const handle=e=>session.handle(e);
function change(e){value=e.target.value;handle(e);}
</script>
<div class="page">
  <p>Focus</p>
  <input id="a" aria-label="First" type="text" {value} oninput={change} onfocus={handle} onblur={handle}/>
  <input id="b" aria-label="Second" type="text" value="b" readonly onfocus={handle} onblur={handle}/>
  <p>Events {log.events}</p><p>Links {log.links}</p>
  <p>App {log.handlers}</p><p>State {log.state}</p>
</div>
