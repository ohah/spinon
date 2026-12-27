import { SourceMap } from 'node:module';

// CLI 세대마다 새 소스맵과 수집 한도를 사용한다. 앱의 메시지 본문과 인수를 받지 않는다.
export function runtimeReporter(session, bundle) {
  const generation = session.generation;
  const {execution,diagnostics=[]} = bundle.report || {};
  const map = new SourceMap(JSON.parse(bundle.map));
  const lines = bundle.code.split('\n');
  let count = 0;
  let failed = false;
  return {
    get failed() { return failed; },
    report(packet) {
      if (failed || generation !== session.generation || typeof packet !== 'string') return;
      const match = /^(debug|log|info|warn|error|exception) (\d{1,7}) (\d{1,8}) (\d{1,8})$/.exec(packet);
      if (!match) return;
      const level = match[1];
      const [args,line,column] = match.slice(2).map(Number);
      const exception = level === 'exception';
      if (!exception && count++ >= 100) return;
      const details = {generation, file:null,line:null,column:null};
      if (line > 0 && column > 0 && column <= lines[line-1]?.length) {
        const loc = map.findEntry(line-1,column-1);
        const name = loc?.originalSource;
        if (loc?.generatedLine === line-1 && loc.originalLine >= 0 && loc.originalColumn >= 0 &&
            name && !/^(?:vendor|spinon|rolldown)\//.test(name) && !/[\\:\x00-\x1f]/.test(name) &&
            !name.startsWith('/') && !name.split('/').includes('..') && name.length <= 240) {
          Object.assign(details,{file:name,line:loc.originalLine+1,column:loc.originalColumn+1});
        }
      }
      if (exception) {
        failed = true;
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
export function observeRuntime(endpoint) {
  let count = 0;
  let pending = Promise.resolve();
  function send(level,args,line=0,column=0) {
    if (level !== 'exception' && ++count > 100) return;
    const headers = {'X-Spinon-Diagnostic':[level,args,line,column].join(' ')};
    pending = pending.then(()=>fetch(endpoint,{method:'POST',headers})).catch(()=>{});
  }
  for (const level of ['debug','log','info','warn','error']) {
    const original = console[level];
    console[level] = function(...args) {
      try {
        const caller = new Error().stack?.split('\n')[2] || '';
        const loc = caller.includes(location.origin+'/app.js:') && caller.match(/:(\d+):(\d+)\)?$/);
        if (loc) send(level,args.length,loc[1],loc[2]);
      } catch {}
      return original.apply(console,args);
    };
  }
  addEventListener('error',e=>{
    if (e.filename === location.origin+'/app.js') send('exception',0,e.lineno,e.colno);
  });
}
