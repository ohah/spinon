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

// Vite에 파일 감시만 맡긴다. 개발용 HTTP 경로와 재빌드 병합은 각 호출자가 관리한다.
export async function watchProject(directory,work,accept,changed){
  const {createServer}=await import('vite');
  const server=await createServer({
    root:directory,configFile:false,envFile:false,publicDir:false,
    cacheDir:join(work,'cache'),logLevel:'silent',
    server:{middlewareMode:true,hmr:false,ws:false,watch:watchOptions(accept)},
    optimizeDeps:{noDiscovery:true,include:[]},
  });
  server.watcher.on('all',(event,file)=>{
    if(['change','add','unlink'].includes(event)&&accept(file))changed(event,file);
  });
  return server;
}
