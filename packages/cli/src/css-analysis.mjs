import {createRequire} from 'node:module';
import {digest} from './graph-files.mjs';

// 보고서만 변환한다. 브라우저와 Stylo에는 번들 안의 원래 CSS를 전달한다.
const require=createRequire(import.meta.url);
const modes=new Set(['style','nested-declarations','layer-statement','layer-block','media','supports','property']);
const limit=Symbol('limit');

function declaration({property,value,vendorPrefix},important) {
  let kind='typed';
  if(property==='custom') {
    property=value.name;
    kind=property.startsWith('--')?'custom':'unknown';
  } else if(property==='unparsed'){
    property=value.propertyId.property;
    vendorPrefix=value.propertyId.vendor_prefix;
    kind='unparsed';
  }
  const entry={property,kind,important};
  const prefixes=vendorPrefix?.length?vendorPrefix:value?.inside?.vendorPrefix;
  if(prefixes?.length)entry.prefixes=prefixes;
  // 토큰과 함수의 구조를 따라가므로 주석과 문자열 속 var는 세지 않는다.
  const references=[];
  function scan(part,depth) {
    if(!part||typeof part!=='object')return;
    if(depth>48)throw limit;
    if(part.type==='var'&&typeof part.value?.name?.ident==='string'){
      references.push({name:part.value.name.ident,fallback:part.value.fallback!=null});
    }
    for(const child of Object.values(part))scan(child,depth+1);
  }
  scan(value,0);
  if(references.length)entry.references=references;
  if(kind==='typed'){
    if(property==='display'&&value.type==='pair'){
      entry.display={outside:value.outside,inside:value.inside.type,listItem:value.isListItem};
    }else if(['align-items','align-self','justify-content','align-content'].includes(property)
      &&typeof value.value==='string'){
      entry.alignment={value:value.value,overflow:value.overflow??null};
    }else if(['flex-direction','flex-wrap','flex-grow','flex-shrink','order','position'].includes(property)
      &&['string','number'].includes(typeof value))entry.value=value;
    else if(value?.type==='rgb')entry.rgba=[value.r,value.g,value.b,value.alpha];
    else if(value?.type==='length-percentage'&&value.value.type==='dimension')entry.length=value.value.value;
  }
  return entry;
}

function summary(roots){
  const rules=[];
  let declarations=0;
  function visit(items,parent,depth){
    if(depth>32)throw limit;
    for(const {type,value} of items) {
      if(rules.length>=1024)throw limit;
      const {loc}=value;
      const rule={id:rules.length,parent,type,line:loc.line+1,column:loc.column};
      rules.push(rule);
      if(!modes.has(type)){
        rule.opaque=true;
        continue;
      }
      if(type==='layer-statement')rule.layers=value.names;
      if(type==='layer-block')rule.layer=value.name;
      if(type==='property')Object.assign(rule,{name:value.name,syntax:value.syntax,inherits:value.inherits,
        hasInitialValue:value.initialValue!=null});
      if(type==='media')rule.query=value.query;
      if(type==='supports')rule.condition=value.condition;
      if(type==='style')rule.selectors=value.selectors;
      if(type==='style'||type==='nested-declarations'){
        const block=value.declarations;
        declarations+=block.declarations.length+block.importantDeclarations.length;
        if(declarations>4096)throw limit;
        rule.declarations=[...block.declarations.map(d=>declaration(d,false)),
          ...block.importantDeclarations.map(d=>declaration(d,true))];
      }
      if(value.rules?.length)visit(value.rules,rule.id,depth+1);
    }
  }
  visit(roots,null,0);
  return {rules,declarations};
}

export function cssAnalysis(css){
  const code=Buffer.from(css);
  const base={parser:'lightningcss@1.33.0',sourceSha256:digest(code)};
  if(code.length>131072)return {...base,status:'limit'};
  try{
    let roots;
    const {transform}=require('lightningcss');
    const {warnings}=transform({filename:'App.css',code,
      visitor:{StyleSheet(sheet){roots=sheet.rules;}}});
    const data=summary(roots);
    if(warnings.length>128)throw limit;
    const partial=warnings.length>0||data.rules.some(rule=>rule.opaque||
      rule.declarations?.some(d=>d.kind==='unknown'||(d.kind==='unparsed'&&!d.references)));
    const report={...base,status:partial?'partial':'parsed',...data,
      warnings:warnings.map(({type,loc})=>({type,line:loc?.line,column:loc?.column}))};
    if(Buffer.byteLength(JSON.stringify(report))>524288)throw limit;
    return report;
  }catch(error){
    if(error===limit||error instanceof RangeError)return {...base,status:'limit'};
    if(error instanceof SyntaxError)return {...base,status:'syntax',line:error.loc?.line,column:error.loc?.column};
    throw error;
  }
}
