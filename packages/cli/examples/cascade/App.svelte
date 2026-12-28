<script>
  let active=$state(false);
</script>
<div class="page">
  <p class="title">변수 검사</p>
  <div class="board" style:--ink={active?'#126b5b':null}>
    <div class={active?'flag active':'flag'}></div>
    <div id="panel" class="panel" style:--delta={active?'2em':null}>
      <div class="stripe" style:--Delta={active?'32px':null}></div>
    </div>
  </div>
  <div class="outside"></div>
  <button onclick={()=>active=!active}>{active?'변수 제거':'변수 설정'}</button>
</div>
