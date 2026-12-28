import {stat} from 'node:fs';
import {join} from 'node:path';

// macOS에서 대량 파일 변경과 겹치면 FSEvents 전달 자체가 여러 초 늦어질 수 있다.
// 프로젝트 입력과 디렉터리만 주기적으로 확인하고, 사용자가 고른 감시 설정은 유지한다.
export function watchOptions(accept,platform=process.platform,env=process.env){
  if(platform!=='darwin'||env.CHOKIDAR_USEPOLLING!==undefined)return undefined;
  return {
    usePolling:true,interval:250,binaryInterval:250,
    ignored:(path,stats)=>Boolean(stats?.isFile()&&!accept(path)),
  };
}

// watchFile의 최초 상태 조회가 add보다 늦으면 두 시점 사이의 덮어쓰기를 놓칠 수 있다.
// 새 파일에 한해서만 한 번 더 읽고, 같은 상태를 보고한 폴링 알림과 합친다.
function firstSample(watcher, interval, changed) {
  const pending=new Map();
  const same=(a,b)=>a&&b&&a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&
    a.mtimeMs===b.mtimeMs&&a.ctimeMs===b.ctimeMs;
  function clear(file) {
    const item=pending.get(file);
    if(item){
      clearTimeout(item.timer);
      pending.delete(file);
    }
    return item;
  }
  function notify(event,file,stats) {
    const previous=clear(file);
    if(event==='change'&&same(previous?.reported,stats))return;
    if(event==='add'&&stats?.isFile()){
      const item={};
      pending.set(file,item);
      item.timer=setTimeout(()=>{
        stat(file,(error,current)=>{
          if(pending.get(file)!==item)return;
          if(watcher.closed||error||!current.isFile()||same(stats,current)){
            clear(file);
            return;
          }
          item.reported=current;
          item.timer=setTimeout(()=>clear(file),interval*2).unref();
          changed('change',file);
        });
      },interval).unref();
    }
    changed(event,file);
  }
  return {notify,stop(){for(const file of pending.keys())clear(file);}};
}

// Vite에 파일 감시만 맡긴다. 개발용 HTTP 경로와 재빌드 병합은 각 호출자가 관리한다.
export async function watchProject(directory,work,accept,changed){
  const {createServer}=await import('vite');
  const watch=watchOptions(accept);
  const server=await createServer({
    root:directory,configFile:false,envFile:false,publicDir:false,
    cacheDir:join(work,'cache'),logLevel:'silent',
    server:{middlewareMode:true,hmr:false,ws:false,watch},
    optimizeDeps:{noDiscovery:true,include:[]},
  });
  const sample=watch&&firstSample(server.watcher,watch.interval,changed);
  const notify=sample?.notify??((event,file)=>changed(event,file));
  const listener=(event,file,stats)=>{
    if(['change','add','unlink'].includes(event)&&accept(file))notify(event,file,stats);
  };
  server.watcher.on('all',listener);
  if(sample){
    const close=server.close.bind(server);
    server.close=(...args)=>{
      server.watcher.off('all',listener);
      sample.stop();
      return close(...args);
    };
  }
  return server;
}
