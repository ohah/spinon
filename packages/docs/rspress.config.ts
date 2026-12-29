import * as path from 'node:path';
import { staticSearchLinks } from './search-hooks.mjs';
import { defineConfig } from '@rspress/core';
import { archiveAnchors, repositoryLinks } from './repository-links.mjs';

const repositoryRoot = path.resolve(import.meta.dirname, '../..');
const configuredOutDir = process.env.SPINON_DOC_OUT_DIR;

export default defineConfig({
  root: path.join(repositoryRoot, 'spec'),
  outDir: configuredOutDir
    ? path.resolve(repositoryRoot, configuredOutDir)
    : path.join(import.meta.dirname, 'build/site'),
  base: process.env.SPINON_DOC_BASE ?? '/spinon/',
  plugins: [staticSearchLinks()],
  themeDir: path.join(import.meta.dirname, 'theme'),
  // 근거 폴더의 빌드 설정과 검증 스크립트를 클라이언트 페이지로 실행하지 않는다.
  route: { extensions: ['.md', '.mdx'] },
  markdown: {
    remarkPlugins: [[repositoryLinks, { root: repositoryRoot }]],
    rehypePlugins: [[archiveAnchors, { root: repositoryRoot, noticeBase: process.env.SPINON_NOTICE_BASE }]],
  },
  lang: 'ko',
  title: '스피논 문서',
  description: '스피논의 구현 상태와 버전별 API 명세',
  icon: '/icon.svg',
  logo: '/logo.svg',
  logoText: '스피논',
  globalStyles: path.join(repositoryRoot, 'spec/styles.css'),
  themeConfig: {
    socialLinks: [
      { icon: 'github', mode: 'link', content: 'https://github.com/ohah/spinon' },
    ],
  },
});
