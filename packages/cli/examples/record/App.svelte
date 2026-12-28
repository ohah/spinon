<script>
  import icon from './icon.png';
  let code = $state('');
  let saves = $state(0);
  function reset() {
    code = '';
    saves = 0;
  }
</script>

<div class="page">
  <div class="brand">
    <img alt="스피논" src={icon}/>
    <p class="title">출석 기록</p>
  </div>
  <input type="text" aria-label="번호" placeholder="번호" value={code} oninput={e => code=e.target.value}/>
  <button disabled={!code || saves > 0} onclick={()=>saves++}><span>저장</span></button>
  <p class="status">{saves ? '저장 ' + saves + '회' : code ? '입력 ' + code : '기록 없음'}</p>
  <ul>{#if saves}<li><p>참가자 {code}</p></li>{/if}</ul>
  <a href="#reset" onclick={reset}>다시 쓰기</a>
</div>
