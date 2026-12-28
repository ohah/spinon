import { Layout as BasicLayout } from '@rspress/core/theme-original';

import { useEffect } from 'react';
import { guardSearchKeys } from '../search-hooks.mjs';

export function Layout() {
  useEffect(() => {
    document.addEventListener('keydown', guardSearchKeys, true);
    return () => document.removeEventListener('keydown', guardSearchKeys, true);
  }, []);
  return <BasicLayout afterNavTitle={<span className="spinon-version" aria-label="현재 문서 버전">0.1.0-draft</span>} />;
}

export * from '@rspress/core/theme-original';
