<script>
import {observe,props} from './trace.js';
let step=$state(0),value=$state(''),log=$state('-');
const p=$derived(props(step,value));
function change(e){observe();value=e.target.value;}
function next(){const result=observe();if(step===5)log=result;else step++;}
</script>
<div class="page">
  <p>Editor</p>
  <input id="field" aria-label="Code" type="text" value={p.value} readonly={p.locked}
    disabled={p.disabled} placeholder={p.hint} oninput={change}/>
  <button onclick={next}>Next</button>
  <p class="access">Access</p><p class="hint">Hint</p><p class="use">Use</p>
  <p>State {step} {log}</p>
</div>
