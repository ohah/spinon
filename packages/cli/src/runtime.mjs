import { SourceMap } from 'node:module';

// CLI 세대마다 새 소스맵과 수집 한도를 사용한다. 앱의 메시지 본문과 인수를 받지 않는다.
export function runtimeReporter(session, bundle) {
  const generation = session.generation;
  const {execution,diagnostics=[]} = bundle.report || {};
  const sources=new Map();
  function coordinates(index) {
    if (bundle.chunks !== true && index!==undefined) return;
    const name=bundle.chunks ? bundle.modules[index] : 'app.js';
    if (!name) return;
    if (!sources.has(name)) {
      const code=bundle.chunks?bundle.files[name]:bundle.code;
      const json=bundle.chunks?bundle.files[name+'.map']:bundle.map;
      sources.set(name,{map:new SourceMap(JSON.parse(json)),lines:code.split('\n')});
    }
    return sources.get(name);
  }
  let count = 0;
  let failed = false;
  let failure = null;
  return {
    get failed() { return failed; },
    get failure() { return failure; },
    report(packet) {
      if (failed || generation !== session.generation || typeof packet !== 'string') return;
      const match = /^(debug|log|info|warn|error|exception) (\d{1,7}) (\d{1,8}) (\d{1,8})(?: (0|[1-9]\d{0,3}))?$/.exec(packet);
      if (!match) return;
      const level = match[1];
      const [args,line,column] = match.slice(2).map(Number);
      const exception = level === 'exception';
      if (!exception && count++ >= 100) return;
      const details = {generation, file:null,line:null,column:null};
      const source=coordinates(match[5]);
      if (source && line > 0 && column > 0 && column <= source.lines[line-1]?.length) {
        const loc = source.map.findEntry(line-1,column-1);
        const name = loc?.originalSource;
        if (loc?.generatedLine === line-1 && loc.originalLine >= 0 && loc.originalColumn >= 0 &&
            name && !/^(?:vendor|spinon|rolldown)\//.test(name) && !/[\\:\x00-\x1f]/.test(name) &&
            !name.startsWith('/') && !name.split('/').includes('..') && name.length <= 240) {
          Object.assign(details,{file:name,line:loc.originalLine+1,column:loc.originalColumn+1});
        }
      }
      if (exception) {
        failed = true;
        failure = {code:'RUNTIME',...details};
        session.invalidate();
        const candidates = diagnostics.filter(d=>d.file && d.file===details.file && d.line===details.line).map(d=>d.api);
        session.record('runtime-error',{...details,execution,candidates:[...new Set(candidates)],code:'RUNTIME',message:'앱에서 예외가 발생했습니다. 코드를 수정해 저장하세요.'});
      } else {
        session.record('console',{...details,level,args});
      }
    },
  };
}

// 브라우저 실행용이다. 앱 스크립트의 행·열만 전송한다. 원래 콘솔 호출은 유지한다.
export function observeRuntime(endpoint, refresh, modules) {
  const prefix=location.origin+'/chunks/';
  const moduleIndex=url=>{
    if (!modules || !url.startsWith(prefix)) return -1;
    const path=url.slice(prefix.length);
    const current=endpoint().split('/').at(-1)+'/';
    return path.startsWith(current) ? modules.indexOf(path.slice(current.length)) : -1;
  };
  let count = 0;
  let pending = Promise.resolve();
  function send(level,args,line=0,column=0,index=-1) {
    if (level !== 'exception' && ++count > 100) return;
    const headers = {'X-Spinon-Diagnostic':[level,args,line,column,...(index>=0?[index]:[])].join(' ')};
    const target = typeof endpoint === 'function' ? endpoint() : endpoint;
    pending = pending.then(()=>fetch(target,{method:'POST',headers})).catch(()=>{});
  }
  for (const level of ['debug','log','info','warn','error']) {
    const original = console[level];
    console[level] = function(...args) {
      try {
        const caller = new Error().stack?.split('\n')[2] || '';
        const source = location.origin+'/app.js';
        if (modules) {
          const frame=caller.match(/(https?:\/\/[^ ()]+):(\d+):(\d+)\)?$/);
          const index=frame ? moduleIndex(frame[1]) : -1;
          if (index>=0) send(level,args.length,frame[2],frame[3],index);
        }
        const loc = (caller.includes(source+':') || caller.includes(source+'?refresh=')) && caller.match(/:(\d+):(\d+)\)?$/);
        if (!modules && loc) send(level,args.length,loc[1],loc[2]);
      } catch {}
      return original.apply(console,args);
    };
  }
  addEventListener('error',e=>{
    const source = location.origin+'/app.js';
    const index=moduleIndex(e.filename||'');
    if (modules ? index<0 : e.filename !== source && !e.filename?.startsWith(source+'?refresh=')) return;
    // 교체 도중 이전 상태에서만 발생한 오류는 새 문서의 실행 오류와 구분한다.
    if (refresh?.pending) refresh.failed = true;
    else send('exception',0,e.lineno,e.colno,index);
  });
}

// 앱 루트와 분리해 마지막 정상 화면의 입력·상태를 보존한다.
export function observeBuild(endpoint, generation, changeStyle) {
  let alert, busy = false;
  setInterval(async () => {
    if (busy) return;
    busy = true;
    try {
      const response = await fetch(endpoint);
      if (!response.ok) return;
      const state = await response.json();
      if (state.generation !== generation) {
        try {
          if (!changeStyle || !await changeStyle(state.generation)) return location.reload();
          generation = state.generation;
        } catch { return location.reload(); }
      }
      if (!state.error) {
        alert?.remove();
        alert = null;
        return;
      }
      const {code,file,line,column} = state.error;
      const title = code === 'RUNTIME' ? '실행 오류' : code === 'PROJECT' ? '스타일 오류' : '빌드 오류';
      const where = file ? [file,line,column].filter(Boolean).join(':') : '';
      const text = [title,where,'수정 후 저장하면 다시 로드합니다.'].filter(Boolean).join(' · ');
      if (!alert) {
        alert = document.createElement('div');
        alert.setAttribute('role','alert');
        alert.setAttribute('data-spinon-diagnostic','');
        alert.style.cssText = 'position:fixed;bottom:16px;left:16px;right:16px;z-index:2147483647;' +
          'background:#35151e;color:#fff4f4;border:1px solid #fe909d;border-radius:10px;' +
          'padding:14px 16px;font:15px/1.5 system-ui;overflow-wrap:anywhere;pointer-events:none';
        document.body.append(alert);
      }
      if (alert.textContent !== text) alert.textContent = text;
    } catch {
      // 서버가 잠시 응답하지 않아도 현재 앱과 마지막 진단을 유지한다.
    } finally {
      busy = false;
    }
  },350);
}
