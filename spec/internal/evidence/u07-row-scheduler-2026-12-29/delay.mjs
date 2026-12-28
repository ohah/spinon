// 이 재현에만 --import로 주입한다. 종속성의 파일과 운영 앱은 변경하지 않는다.
const immediate=globalThis.setImmediate;
let delayed=0,completed=0;
globalThis.setImmediate=function(callback,...args){
  if(callback.name!=='performWorkUntilDeadline')return immediate(callback,...args);
  delayed++;
  return setTimeout(()=>{
    immediate(()=>{
      completed++;
      callback(...args);
    });
  },80);
};
process.on('exit',()=>{
  console.log(JSON.stringify({delayed,completed}));
  if(!delayed||completed!==delayed)process.exitCode=1;
});
