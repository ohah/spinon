import {transform} from 'lightningcss';
import postcss from 'postcss';
import {relativeStyle,styleId,validModule} from './style-assets.mjs';
import {Diagnostic,demand} from './common.mjs';
import {maskLocalPng} from './graph-background.mjs';
import {readStylesheet,unsupportedStyleIndex} from './graph-import.mjs';

// 로컬 표기는 규칙을 읽을 때 벗긴다. 전역 이름은 내보내기와 클래스 조합에서 제외한다.
const className=/:global\(\.([a-zA-Z_][\w-]*)\)|\.([a-zA-Z_][\w-]*)/g;
const selector=/^(?:\.[a-zA-Z_][\w-]*|:(?:local|global)\(\.[a-zA-Z_][\w-]*\)|:(?:active|focus|hover|disabled|checked|first-child|last-child)|[\t\n\r\f ,>+~])+$/;

function rulesOf(source,file) {
  // 이름을 변환하기 전 원래 행과 열에서 외부 참조를 검사한다.
  const bad=unsupportedStyleIndex(maskLocalPng(source));
  if (bad>=0) {
    const lines=source.slice(0,bad).split(/\r\n?|\n/);
    throw new Diagnostic('BUILD','CSS Modules에는 지시문, 이스케이프와 로컬 배경 PNG 외의 URL을 사용할 수 없습니다.',
      {file,line:lines.length,column:lines.at(-1).length+1});
  }
  let sheet;
  try { sheet=postcss.parse(source,{from:file}); }
  catch(error) {
    throw new Diagnostic('BUILD','CSS Modules의 문법을 확인하세요.',{file,line:error.line,column:error.column});
  }
  const rules=sheet.nodes.filter(rule=>rule.type!=='comment');
  for (const rule of rules) {
    const {line,column}=rule.source.start;
    demand(rule.type==='rule' && selector.test(rule.selector) && !rule.raws.selector &&
      rule.nodes.every(n=>n.type==='comment' || n.type==='decl' && !/^compose-with$/i.test(n.prop)),
      'BUILD','CSS Modules에는 로컬 클래스 선택자와 일반 선언만 사용할 수 있습니다.',{file,line,column});
    rule.selector=rule.selector.replace(/:local\((\.[a-zA-Z_][\w-]*)\)/g,'$1');
    for (const branch of rule.selector.split(',')) {
      demand(branch.replace(/:global\(\.[a-zA-Z_][\w-]*\)/g,'').includes('.'),
        'BUILD','각 선택자에는 로컬 클래스가 필요합니다.',{file,line,column});
    }
  }
  return {rules,sheet};
}

// 빈 규칙에서도 클래스 이름을 추출하도록 선택자별로 같은 선언을 준다.
// 이 입력은 이름을 얻는 데만 쓰고 출력의 실제 선언과 주석은 원문에서 가져온다.
function localNames(rules,file,pattern) {
  const selectors=rules.map(rule=>rule.selector.replace(/[\r\n\f]/g,' ')+'{color:initial}').join('\n');
  let result;
  try {
    result=transform({filename:file,code:Buffer.from(selectors),cssModules:{
      pure:true,pattern,animation:false,grid:false,container:false,customIdents:false,
    }});
  } catch(error) {
    const {line,column}=rules[error.loc?.line-1]?.source.start??{};
    throw new Diagnostic('BUILD','CSS Modules의 로컬 클래스 선택자를 확인하세요.',{file,line,column});
  }
  demand(!result.warnings.length && result.exports,'BUILD','CSS Modules의 선택자를 확인하세요.',{file});
  return result.exports;
}

// 다른 클래스가 가져간 이름은 이후에 바꾸지 않는다. 이미 펼친 문자열만 이어서
// 소스 순서를 유지하고, 같은 이름이 두 경로로 들어와도 그대로 둔다.
function compose(rules,file,names,budget,load) {
  const dependencies=new Map(),compositions=[];
  const expanded=new Map(),used=new Set();
  let bytes=0;
  for (const rule of rules) {
    const selector=rule.selector;
    const added=[];
    for (const decl of rule.nodes) {
      if (decl.type!=='decl' || !/^composes$/i.test(decl.prop)) continue;
      const {line,column}=decl.source.start;
      const at={file,line,column};
      const from=/^([a-zA-Z_][\w-]*(?:[\t\n\r\f ]+[a-zA-Z_][\w-]*)*)[\t\n\r\f ]+from[\t\n\r\f ]+(['"])(\.\.?\/[./a-z0-9_-]+\.module\.css)\2$/.exec(decl.value);
      const list=from?from[1]:decl.value;
      const targets=selector.split(',').map(s=>s.trim());
      const unique=new Set(targets);
      demand(decl.prop==='composes' && !decl.important && !decl.raws.value &&
        targets.every(s=>/^\.[a-zA-Z_][\w-]*$/.test(s)) && unique.size===targets.length &&
        /^[a-zA-Z_][\w-]*(?:[\t\n\r\f ]+[a-zA-Z_][\w-]*)*$/.test(list),
        'BUILD','composes의 클래스 이름과 모듈 경로를 확인하세요.',at);
      const keys=list.split(/[\t\n\r\f ]+/);
      let imported;
      if (from) {
        const specifier=from[3],name=relativeStyle(file,specifier);
        demand(validModule(name),'BUILD','조합할 CSS 모듈의 프로젝트 경로를 확인하세요.',at);
        const index=decl.prop.length+decl.raws.between.length+decl.value.length-specifier.length-2;
        const site=decl.positionBy({index});
        compositions.push({name,line:site.line,column:site.column,specifier});
        if (!dependencies.has(name)) dependencies.set(name,{file,line:site.line,column:site.column,specifier});
        imported=load(name,dependencies.get(name)).classes;
      }
      for (const target of targets) {
        const key=target.slice(1);
        demand(!used.has(key),'BUILD','이미 조합에 쓰인 클래스의 composes를 바꿀 수 없습니다.',at);
        let value=expanded.get(key)??names[key].name;
        for (const parent of keys) {
          const part=imported ? (Object.hasOwn(imported,parent) ? imported[parent] : undefined) :
            (!unique.has('.'+parent) && expanded.get(parent));
          demand(part,'BUILD','조합할 로컬 클래스가 없거나 자기 자신을 참조했습니다.',at);
          bytes+=1+part.length;
          budget.additions-=1+part.length;
          demand(budget.additions>=0,'BUILD','조합으로 추가되는 클래스 이름의 합계가 1 MiB를 넘습니다.',at);
          value+=' '+part;
          if (!imported) used.add(parent);
        }
        expanded.set(key,value);
      }
      added.push(decl);
    }
    for (const decl of added) decl.remove();
    for (const [,,key] of selector.matchAll(className)) {
      if (key && !expanded.has(key)) expanded.set(key,names[key].name);
    }
  }
  return {expanded,bytes,dependencies,compositions};
}

// JS 모듈과 CSS 조합이 한 빌드의 원본, 변환 결과와 한도를 공유한다.
export function classModules(root,available=1048576,compositionBudget=1048576) {
  const modules=new Map(),reading=new Set();
  const budget={input:available,output:available,additions:compositionBudget};
  function load(file,at={file}) {
    demand(validModule(file),'BUILD','프로젝트 안의 CSS 모듈을 지정하세요.',at);
    if (modules.has(file)) return modules.get(file);
    demand(!reading.has(file),'BUILD','CSS Modules 조합에 순환 참조가 있습니다.',at);
    demand(reading.size+modules.size<31,'BUILD','진입점과 스타일 전체는 최대 32개입니다.',at);
    let source;
    try { source=readStylesheet(root,file,budget.input); }
    catch { throw new Diagnostic('BUILD','프로젝트 안의 일반 CSS 모듈과 전체 1 MiB 한도를 확인하세요.',at); }
    budget.input-=Buffer.byteLength(source);
    reading.add(file);
    const sheet=convert(source,file,budget,load);
    reading.delete(file);
    modules.set(file,sheet);
    return sheet;
  }
  return {modules,load};
}

export function classModule(root,file,available,compositionBudget) {
  return classModules(root,available,compositionBudget).load(file);
}

// 선택자를 늘리거나 composes를 없애도 남은 선언의 본문은 그대로다.
// 주소를 보고하거나 오류를 표시할 때 출력의 위치를 원본 선언 안의 위치로 돌린다.
function serialize(sheet,source) {
  let css='';
  const spans=[];
  postcss.stringify(sheet,(text,node)=>{
    if (node?.type==='decl' && /url\s*\(/i.test(text)) {
      spans.push({start:css.length,end:css.length+text.length,original:node.source.start.offset});
    }
    css+=text;
  });
  return {css,urlLocations:spans.length?{source,spans}:undefined};
}

function convert(source,file,budget,load) {
  const stem=file.slice(0,-'.module.css'.length);
  const id=styleId(file);
  const {rules,sheet}=rulesOf(source,file);
  const pattern=file.includes('/') ? 'spm_nested_'+id.slice(4,-4)+'_[local]' : 'spm_'+stem.length+'_'+stem+'_[local]';
  const names=localNames(rules,file,pattern);
  const seen=new Set();
  const selectors=[];
  for (const rule of rules) {
    const {line,column}=rule.source.start;
    selectors.push(rule.selector.replace(className,(_,global,key)=>{
      if (global) return '.'+global;
      demand(key!=='default' && key!=='__proto__' && Object.hasOwn(names,key) &&
        !names[key].composes.length && names[key].name===pattern.replace('[local]',key),
        'BUILD','CSS Modules에서 내보낼 수 없는 클래스입니다.',{file,line,column});
      seen.add(key);
      return '.'+names[key].name;
    }));
  }
  demand(seen.size && seen.size===Object.keys(names).length,'BUILD','내보낸 클래스와 선택자가 다릅니다.',{file});
  const {expanded,bytes,dependencies,compositions}=compose(rules,file,names,budget,load);
  for (const [index,rule] of rules.entries()) rule.selector=selectors[index];
  const {css,urlLocations}=serialize(sheet,source);
  budget.output-=Buffer.byteLength(css);
  demand(budget.output>=0,'BUILD','CSS Modules 변환 뒤 전체 스타일이 1 MiB를 넘습니다.',{file});
  const classes=Object.fromEntries([...seen].sort().map(key=>[key,expanded.get(key)]));
  const bindings=Object.entries(classes).map(([key,value],i)=>
    'const c'+i+'='+JSON.stringify(value)+';export {c'+i+' as '+JSON.stringify(key)+'};');
  const js=bindings.join('\n')+'\nexport default '+JSON.stringify(classes)+';';
  return {id,file,source:css,classes,js,dependencies,compositions,urlLocations,originalBytes:Buffer.byteLength(source),compositionBytes:bytes};
}
