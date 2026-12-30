import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {dirname,join} from 'node:path';
import {digest} from '../../src/graph-files.mjs';

// 2×2의 좌상·우상·좌하·우하 네 칸을 각각 빨강·초록·파랑·반투명 노랑으로 칠한다.
export const image='images/panel/tile.png',face='assets/fonts/face.ttf';
export const tile=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGP4z8DwHwwZGP7///+foQEAR0sIef1ucm8AAAAASUVORK5CYII=','base64');
export const changed=Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAF0lEQVR4nGNwYGD4D4YMDP/////P0AAAOpwHumPVg4gAAAAASUVORK5CYII=','base64');
export const font=readFileSync(new URL('../../../../tests/fixtures/resources/c15/Ahem.ttf',import.meta.url));
export const imageId='spinon:///images/'+digest(image)+'.png',fontId='spinon:///fonts/4168656d.ttf';
export const project={
  'App.jsx':`import {useState} from 'react'
export default function App(){
  const [text,set]=useState("Open")
  async function open(){
    const result=await import('./panel.js')
    set(result.title)
  }
  return <div><button id="go" onClick={open}>{text}</button><div id="tile"></div><p id="sample">XXXX</p></div>
}`,
  'panel.js':"import './theme.css';export const title='Ready';",
  'theme.css':'@import "./type.css";\nbody{margin:0}#app{padding:24px}#go{width:120px;height:44px}\n'+
    '#tile{width:48px;height:48px;background-image:URL( ./'+image+' );background-size:48px 48px}\n'+
    '#sample{margin:0;color:#da1066;font-family:"Ahem";font-size:20px;line-height:40px}',
  'type.css':'@font-face{font-family:"Ahem";src:URL( '+face+' ) format("truetype")}',
  [image]:tile,[face]:font,
};
export function save(dir,files=project){
  for(const [file,data] of Object.entries(files)){
    mkdirSync(dirname(join(dir,file)),{recursive:true});
    writeFileSync(join(dir,file),data);
  }
}

export const reference={
  'index.html':'<!doctype html><div id="app"><div><button id="go">Open</button><div id="tile"></div><p id="sample">XXXX</p></div></div>'+
    '<script>const go=document.querySelector("#go");go.onclick=()=>{const link=document.createElement("link");'+
    'link.rel="stylesheet";link.href="theme.css";link.onload=()=>go.textContent="Ready";document.head.append(link)}</script>',
  'theme.css':project['theme.css'],'type.css':project['type.css'],[image]:tile,[face]:font,
};
export const styles=['theme.css','type.css'];
export const edit={file:image,bytes:changed,id:imageId};
export const checkInputs=[
  ['both',{}],
  ['image',{'type.css':'p{color:red}'}],
  ['font',{'theme.css':'@import "./type.css";'}],
  ['lazyRoot',{'theme.css':'@import "./type.css";','type.css':'@font-face{font-family:"Ahem";src:url("./face.ttf") format("truetype")}','face.ttf':font}],
];
