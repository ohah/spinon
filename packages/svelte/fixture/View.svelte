<script>
  let ready = $state(false);
  let count = $state(0);
  let items = $state(['a','b','c']);
  let selected = $state(false);
  let calls = [];
  export function update() {
    ready = true;
    items = ['c','d','a'];
  }
  export function replace() { selected = true; }
  export function history() { return [...calls]; }
  function old() { calls.push('old'); }
  function click() { calls.push('new'); count += 1; }
</script>

<div id="app" class={ready ? 'active' : 'initial'}><button disabled={!ready} onclick={selected ? click : old}>확인 {count}</button>왼쪽<span>{ready ? '변경' : '처음'}</span>오른쪽{#if ready}<p>문단</p>{/if}<input type="text" value={ready ? '둘' : '하나'} disabled={!ready}/><img alt="설명" src="/local.png"/><a href={ready ? '/detail' : '/list'}>링크</a><ul>{#each items as item (item)}<li id={item}>{item}</li>{/each}</ul></div>
