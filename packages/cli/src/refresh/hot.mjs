import { parse } from '@babel/parser';
import babel from '@babel/traverse';
import MagicString from 'magic-string';
import { digest } from '../graph-files.mjs';

function hot(node) {
  const meta=node?.object;
  return node?.type==='MemberExpression' && !node.computed && node.property.name==='hot' &&
    meta?.type==='MetaProperty' && meta.meta.name==='import' && meta.property.name==='meta';
}

// 정적인 의존성이 없는 모듈만 수락한다. 문법만 비슷한 일반 객체나 문자열은 건드리지 않는다.
export function leaf(source,id) {
  if (!/\.[jt]s$/.test(id)) return null;
  let tree;
  try {
    tree=parse(source,{sourceType:'module',plugins:id.endsWith('.ts')?['typescript']:[],createImportExpressions:true});
  } catch {return null;}
  const names=[];
  let guard;
  for (const statement of tree.program.body) {
    if (statement.type==='IfStatement' && hot(statement.test)) {
      if (guard || statement.alternate || statement.consequent.type!=='BlockStatement') return null;
      guard=statement;
    } else if (statement.type==='ExportNamedDeclaration') {
      const decl=statement.declaration;
      if (!decl || decl.declare) return null;
      if (decl.type==='FunctionDeclaration' && decl.id) names.push(decl.id.name);
      else if (decl.type==='VariableDeclaration' && decl.kind==='const') {
        for (const variable of decl.declarations) {
          if (variable.id.type!=='Identifier') return null;
          names.push(variable.id.name);
        }
      } else return null;
    } else if (!['VariableDeclaration','FunctionDeclaration','ExpressionStatement'].includes(statement.type)) return null;
  }
  if (!guard || !names.length || names.some(name=>/^use[A-Z0-9]/.test(name))) return null;
  const registered=new Set();
  const allowed=new Set([guard.test]);
  for (const statement of guard.consequent.body) {
    const call=statement.expression;
    const method=call?.callee;
    if (call?.type!=='CallExpression' || method?.type!=='MemberExpression' ||
        method.computed || !hot(method.object)) continue;
    const key=method.property.name;
    const [fn]=call.arguments;
    if (!['accept','dispose'].includes(key) || registered.has(key) || call.arguments.length!==1 ||
        !['FunctionExpression','ArrowFunctionExpression'].includes(fn.type) || fn.async || fn.generator) return null;
    registered.add(key);
    allowed.add(method.object);
  }
  if (registered.size!==2) return null;
  let valid=true;
  const edits=new MagicString(source);
  babel.default(tree,{
    MetaProperty(path) {
      const parent=path.parent;
      const field=path.parentPath.parent;
      const data=field?.type==='MemberExpression' && !field.computed && field.object===parent &&
        field.property.name==='data' && parent.start>=guard.consequent.start && parent.end<=guard.consequent.end;
      if (!hot(parent) || (!allowed.has(parent) && !data) || path.scope.getBinding('globalThis')) {
        valid=false;
        return;
      }
      edits.overwrite(parent.start,parent.end,'globalThis.__spinonRefresh.module('+JSON.stringify(id)+')');
    },
    VariableDeclaration({node}) {
      if (node.kind==='var' && node.start>=guard.start && node.end<=guard.end) valid=false;
    },
    ImportExpression() {valid=false;},
    AwaitExpression(path) {if(!path.getFunctionParent()) valid=false;},
    ForOfStatement(path) {if(path.node.await && !path.getFunctionParent()) valid=false;},
    CallExpression({node}) {
      if (node.callee.type==='Identifier' && ['require','eval'].includes(node.callee.name)) valid=false;
    },
  });
  if (!valid) return null;
  return {
    imports:[],key:digest(JSON.stringify(['hot',names.sort()])),
    hot:{id,names,
      transform(path,production=false) {
        const output=production?new MagicString(source).remove(guard.start,guard.end):edits;
        return {code:output.toString(),map:output.generateMap({source:path,includeContent:true,hires:true})};
      },
    },
  };
}
