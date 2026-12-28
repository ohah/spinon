import {execFileSync} from "node:child_process";
import {randomUUID} from "node:crypto";
import {writeFileSync} from "node:fs";

const session="indices-"+randomUUID();
const agent=(...args)=>execFileSync("agent-browser",["--session",session,...args],{encoding:"utf8",timeout:30000,stdio:"pipe"});
const read=()=>{
 const element=document.getElementById("box");
 const report=style=>{
  const attempt=fn=>{try{return fn();}catch(e){return e.name;}};
  const names=Array.from(style);
  return {length:style.length,names,descriptor:Object.getOwnPropertyDescriptor(style,"0"),
    iterator:typeof style[Symbol.iterator],first:style[0],keys:Object.keys(style).slice(0,3),
    item:[style.item(-1),style.item(4294967296),attempt(()=>style.item()),attempt(()=>style.item(Symbol()))],
    writes:[attempt(()=>Reflect.set(style,"0","x")),attempt(()=>Reflect.deleteProperty(style,"0")),
      attempt(()=>Reflect.defineProperty(style,"0",{value:"new"})),style[0],attempt(()=>Reflect.set(style,"77777","x")),style[77777]],
    extra:Reflect.deleteProperty(style,"77777")};
 };
 return {browser:navigator.userAgent,mode:document.compatMode,computed:report(getComputedStyle(element)),
   inline:report(element.style),detached:report(getComputedStyle(document.createElement("span")))};
};
try{
 agent("open","about:blank");
 agent("eval",'document.open();document.write(\'<!doctype html><div id="box" style="margin: 4px; background-color: red"></div>\');document.close()');
 const out=JSON.parse(agent("eval",'('+read+')()'));
 writeFileSync(process.argv[2],JSON.stringify(out,null,2)+'\n',{flag:"wx"});
 for(const data of [out.computed,out.inline,out.detached]){
   const {names,...rest}=data;
   console.log(names.slice(0,3),JSON.stringify(rest));
 }
}finally{agent("close");}
