import Refresh from 'react-refresh/runtime';
import React from 'react';
import * as jsx from 'react/jsx-runtime';

// 렌더러가 초기화될 때 등록할 수 있도록 먼저 훅을 설치한다.
Refresh.injectIntoGlobalHook(globalThis);

function invoke(fn,argument) {
  const value=fn(argument);
  if (typeof value?.then==='function') {
    Promise.resolve(value).catch(()=>{});
    throw new Error('비동기 모듈 교체는 전체 리로드가 필요합니다.');
  }
}

// 앱 묶음이 교체되면 직전 세대만 정리하고 파일별 data를 새 모듈에서 재사용한다.
function lifecycle() {
  let current=new Map(),pending;
  const fail=()=>{throw new Error('모듈의 교체 등록을 확인하세요.');};
  function record(id) {
    const data=current.get(id)?.api.data ?? Object.create(null);
    const next={};
    const register=key=>fn=>{
      if (typeof fn!=='function' || next[key] || pending?.get(id)!==next) fail();
      next[key]=fn;
    };
    next.api=Object.freeze({data,accept:register('accept'),dispose:register('dispose')});
    return next;
  }
  return {
    begin(ids) {
      if (pending || new Set(ids).size!==ids.length ||
          (current.size && (current.size!==ids.length || ids.some(id=>!current.has(id))))) fail();
      pending=new Map(ids.map(id=>[id,record(id)]));
      for (const previous of current.values()) invoke(previous.dispose,previous.api.data);
    },
    module(id) {
      return (pending??current).get(id)?.api ?? fail();
    },
    finish(modules) {
      if (!modules.length && !current.size && !pending) return;
      if (!pending || pending.size!==modules.length) fail();
      const seen=new Set();
      for (const [id] of modules) {
        const value=pending.get(id);
        if (!value?.accept || !value.dispose || seen.has(id)) fail();
        seen.add(id);
      }
      for (const [id,namespace] of modules) {
        const previous=current.get(id);
        if (previous) invoke(previous.accept,namespace);
      }
      current=pending;
      pending=undefined;
    },
  };
}

export function start(root, flush) {
  const hot=lifecycle();
  const session = {
    react: React, jsx, version: 0,
    begin:hot.begin,
    module:hot.module,
    accept(families,modules=[]) {
      hot.finish(modules);
      for (const [component, id, signature] of families) {
        Refresh.setSignature(component, signature);
        Refresh.register(component, id + ' default');
      }
      if (!session.version) {
        flush(() => root.render(React.createElement(families[0][0])));
      } else {
        const result = Refresh.performReactRefresh();
        if (result?.updatedFamilies.size !== families.length || result.staleFamilies.size || root.inspect?.().failed) {
          throw new Error('React 상태를 유지할 수 없습니다.');
        }
      }
      if (!Refresh._getMountedRootCount()) throw new Error('교체할 루트를 찾을 수 없습니다.');
      session.version++;
    },
  };
  globalThis.__spinonRefresh = session;
}
