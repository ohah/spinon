import Refresh from 'react-refresh/runtime';
import React from 'react';
import * as jsx from 'react/jsx-runtime';

// 렌더러가 초기화될 때 등록할 수 있도록 먼저 훅을 설치한다.
Refresh.injectIntoGlobalHook(globalThis);

export function start(root, flush) {
  const session = {
    react: React, jsx, version: 0,
    accept(families) {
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
