import {digest} from '../../src/graph-files.mjs';
import {face,font,image,tile,save as write} from '../asset-urls/fixture.mjs';

export const theme='ui/panel/theme.css',child='ui/panel/parts/theme.css';
export const panel='ui/panel/card.module.css',base='ui/shared/card.module.css';
export const webBase='ui/shared/spm-card.css',webPanel='ui/panel/spm-card.css';
export const styles=[theme,child,webBase,webPanel];
export const project={
  'App.jsx':`import {useState} from 'react'
export default function App(){
  const [view,set]=useState({title:'Open',icon:''})
  async function open(){
    const result=await import('./ui/panel/show.js')
    set(result.view)
  }
  return <div><button id="go" onClick={open}>{view.title}</button><div id="tile" className={view.icon}></div><p id="sample">XXXX</p></div>
}`,
  'ui/panel/show.js':"import './theme.css'\nimport {icon} from './card.module.css'\nexport const view={title:'Ready',icon}",
  [theme]:'@import URL( "parts/theme.css" );\nbody{margin:0}#app{padding:24px}#go{width:120px;height:44px}',
  [child]:'@font-face{font-family:"Ahem";src:url(../../../'+face+')}\n'+
    '#sample{margin:0;color:#da1066;font-family:"Ahem";font-size:20px;line-height:40px}',
  [base]:'.icon{width:48px;background-image:url(../../'+image+');background-size:48px 48px}',
  [panel]:'.icon{composes: icon from "../shared/card.module.css";height:48px}',
  [image]:tile,[face]:font,
};
export const save=(dir,files=project)=>write(dir,files);
// 기준 HTML은 조합한 두 클래스가 내보낼 선언을 직접 적용한다.
export const reference={
  'index.html':'<!doctype html><div id="app"><div><button id="go">Open</button><div id="tile"></div><p id="sample">XXXX</p></div></div>'+
    '<script>const go=document.querySelector("#go");go.onclick=()=>{const link=document.createElement("link");'+
    'link.rel="stylesheet";link.href="'+theme+'";link.onload=()=>go.textContent="Ready";document.head.append(link)}</script>',
  [theme]:project[theme]+'\n#tile{width:48px;height:48px;background-image:url(../../'+image+');background-size:48px 48px}',
  [child]:project[child],[face]:font,[image]:tile,
};
export const checkInputs=[
  ['both',{}],
  ['module',{'ui/panel/show.js':"import {icon} from './card.module.css';export const view={title:'Ready',icon}"}],
  ['import',{'App.jsx':'export default function App(){return <p/>}','App.css':'@import "./'+theme+'";'}],
  ['root',{'App.jsx':'export default function App(){return <p/>}','App.css':'@import "./theme.css";','theme.css':'p{color:green}'}],
];
export const mobileId=path=>'sps-'+digest(path).slice(0,60)+'.css';
export const edit={file:child,bytes:Buffer.from(project[child].replace('#da1066','#da1065')),id:mobileId(child)};
