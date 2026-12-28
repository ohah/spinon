// Rspress 2.0.22는 색인을 먼저 직렬화한 다음 페이지 자료에 extendPageData를 적용한다.
// 처음 색인을 읽는 도중 검색하면 afterSearch를 거치지 않으므로 색인에 정적 경로를 쓴다.
export function staticSearchLinks() {
  const paths = new WeakMap();
  return {
    name: 'spinon-static-search-links',
    modifySearchIndexData(pages, production) {
      if (!production) return;
      for (const page of pages) {
        const path = page.routePath;
        if (!/^\/(?!\/)/.test(path) || path.endsWith('/') || path.endsWith('.html')) continue;
        paths.set(page, path);
        page.routePath = path + '.html';
      }
    },
    extendPageData(page) {
      if (!paths.has(page)) return;
      page.routePath = paths.get(page);
      paths.delete(page);
    },
  };
}

// 결과가 없으면 기본 테마의 Enter는 없는 제안을 열고 방향키는 0으로 나눈다.
export function guardSearchKeys(event) {
  if (event.isComposing || !['Enter', 'ArrowUp', 'ArrowDown'].includes(event.code)) return;
  const field = event.target;
  if (!field?.matches?.('input.rp-search-panel__input')) return;
  const modal = field.closest('.rp-search-panel__modal');
  if (!modal) return;
  if (!field.value || modal.querySelector('.rp-search-panel__search-icon--loading')
      || !modal.querySelector('.rp-suggest-item--current a[href]')) {
    event.stopPropagation();
  }
}
