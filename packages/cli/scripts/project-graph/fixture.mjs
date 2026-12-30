import {project as files,save as write} from '../feature-entries/fixture.mjs';
export {runtimeId} from '../feature-entries/fixture.mjs';

export const project={
  ...files,
  'App.jsx':`import {useState} from 'react'
import {heading} from './title'
import './title'
import {discard} from './unused.js'
import {load} from './routes.js'
export default function App(){
  const [view,set]=useState({title:heading,icon:''})
  async function open(){
    const same=await import('./title')
    const first=await load()
    const second=await import('./ui/panel/show.js')
    if(same.heading===heading && first===second)set(first.view)
  }
  return <div><button id="go" onClick={open}>{view.title}</button><div id="tile" className={view.icon}></div><p id="sample">XXXX</p></div>
}`,
  'title.ts':"import type {Label} from './type-only'\nexport const heading:Label='Open'",
  'routes.js':"export const load=()=>import('./ui/panel/show.js')",
  'unused.js':"export const discard=1",
  'ui/panel/show.js':`import './theme.css'
import './theme.css'
import {icon} from './card.module.css'
import picture from '../../images/panel/tile.png'
export const view={title:'Ready',icon,picture}`,
};
export const broken={'routes.js':"// 화면\r\nexport const load=()=>import('./missing.js')"};
export const save=(dir,overrides={})=>write(dir,{...project,...overrides});
