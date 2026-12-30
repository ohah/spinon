import {transform} from 'lightningcss';
import postcss from 'postcss';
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
// 재귀 없이 소스 순서를 유지하고, 같은 이름이 두 경로로 들어와도 그대로 둔다.
function compose(rules,file,names,available) {
  const expanded=new Map(),used=new Set();
  let bytes=0;
  for (const rule of rules) {
    const selector=rule.selector;
    const added=[];
    for (const decl of rule.nodes) {
      if (decl.type!=='decl' || !/^composes$/i.test(decl.prop)) continue;
      const {line,column}=decl.source.start;
      const at={file,line,column};
      const targets=selector.split(',').map(s=>s.trim());
      const unique=new Set(targets);
      demand(decl.prop==='composes' && !decl.important && !decl.raws.value &&
        targets.every(s=>/^\.[a-zA-Z_][\w-]*$/.test(s)) && unique.size===targets.length &&
        /^[a-zA-Z_][\w-]*(?:[\t\n\r\f ]+[a-zA-Z_][\w-]*)*$/.test(decl.value),
        'BUILD','composes에는 로컬 클래스 선택자와 같은 파일의 키를 쓰세요.',at);
      const keys=decl.value.split(/[\t\n\r\f ]+/);
      for (const target of targets) {
        const key=target.slice(1);
        demand(!used.has(key),'BUILD','이미 조합에 쓰인 클래스의 composes를 바꿀 수 없습니다.',at);
        let value=expanded.get(key)??names[key].name;
        for (const parent of keys) {
          demand(expanded.has(parent) && !unique.has('.'+parent),
            'BUILD','앞에서 선언한 다른 로컬 클래스만 조합할 수 있습니다.',at);
          const part=expanded.get(parent);
          bytes+=1+part.length;
          demand(bytes<=available,'BUILD','조합으로 추가되는 클래스 이름의 합계가 1 MiB를 넘습니다.',at);
          value+=' '+part;
          used.add(parent);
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
  return {expanded,bytes};
}

export function classModule(root,file,available,compositionBudget=1048576,outputBudget=available) {
  const stem=file.slice(0,-'.module.css'.length);
  const id='spm-'+stem+'.css';
  const source=readStylesheet(root,file,available);
  const {rules,sheet}=rulesOf(source,file);
  const pattern='spm_'+stem.length+'_'+stem+'_[local]';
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
  const {expanded,bytes}=compose(rules,file,names,compositionBudget);
  for (const [index,rule] of rules.entries()) rule.selector=selectors[index];
  const css=sheet.toString();
  demand(Buffer.byteLength(css)<=outputBudget,'BUILD','CSS Modules 변환 뒤 전체 스타일이 1 MiB를 넘습니다.',{file});
  const classes=Object.fromEntries([...seen].sort().map(key=>[key,expanded.get(key)]));
  const bindings=Object.entries(classes).map(([key,value],i)=>
    'const c'+i+'='+JSON.stringify(value)+';export {c'+i+' as '+JSON.stringify(key)+'};');
  const js=bindings.join('\n')+'\nexport default '+JSON.stringify(classes)+';';
  return {id,file,source:css,classes,js,originalBytes:Buffer.byteLength(source),compositionBytes:bytes};
}
