import { createElement as h, useId, useLayoutEffect, useMemo, useRef, useState } from 'react';

// 행 경계의 단위는 CSS 픽셀이다. 레이아웃의 단정도 부동소수점에서도 정수 위치를 보존한다.
export function rowOffsets(heights) {
  if (!Array.isArray(heights)) throw new TypeError('행 높이 배열이 필요합니다');
  const offsets = [0];
  for (const height of heights) {
    const previous = offsets.at(-1);
    if (!Number.isSafeInteger(height) || height < 1 || previous + height > 16_777_215) {
      throw new RangeError('행 높이는 양의 정수이고 전체는 16,777,215px 이하여야 합니다');
    }
    offsets.push(previous + height);
  }
  return offsets;
}

// 끝이 화면 윗변을 넘는 첫 행부터 시작이 아랫변에 닿는 행 직전까지 포함한다.
export function visibleRows(offsets, top, height, overscan) {
  if (!Number.isSafeInteger(overscan) || overscan < 0) throw new RangeError('여유 행 수가 잘못됐습니다');
  const count = offsets.length - 1;
  const total = offsets[count];
  const y = Math.max(0, Math.min(top, total - height));
  const bound = (index, limit) => {
    let low = 0, high = count;
    while (low < high) {
      const mid = (low + high) >>> 1;
      if (offsets[mid + index] < limit || (index && offsets[mid + index] === limit)) low = mid + 1;
      else high = mid;
    }
    return low;
  };
  const start = Math.max(0, bound(1, y) - overscan);
  const end = Math.min(count, bound(0, y + height) + overscan);
  return {start, end, before: offsets[start], after: total - offsets[end]};
}

const indexKey = index => index;
const web = typeof window !== 'undefined' && typeof window.addEventListener === 'function';

// 관찰한 폭이 바뀌면 화면을 벗어난 행도 새 폭에서 다시 측정해야 한다.
export function measuredRows(initial, previous, width, samples) {
  if (!Number.isFinite(width) || width <= 0) throw new RangeError('행 너비가 잘못됐습니다');
  const current = previous?.initial === initial && previous.width === width ? previous : initial;
  let heights = current.heights;
  for (const [index, height] of samples) {
    if (!Number.isSafeInteger(index) || index < 0 || index >= heights.length) {
      throw new RangeError('행 번호가 잘못됐습니다');
    }
    if (heights[index] === height) continue;
    if (heights === current.heights) heights = heights.slice();
    heights[index] = height;
  }
  if (current === previous && heights === current.heights) return previous;
  const offsets = heights === initial.heights ? initial.offsets : rowOffsets(heights);
  return {initial, width, heights, offsets};
}

function observeRows(id, start, end, apply) {
  const children = document.getElementById(id)?.children;
  if (children?.length !== end - start + 2) throw new Error('측정할 행을 찾을 수 없습니다');
  const indices = new Map();
  const observer = new ResizeObserver(entries => {
    const samples = [];
    let width;
    for (const {target, borderBoxSize} of entries) {
      if (!indices.has(target)) continue;
      const {inlineSize, blockSize} = borderBoxSize[0];
      if (width !== undefined && width !== inlineSize) throw new RangeError('행 너비가 다릅니다');
      width = inlineSize;
      samples.push([indices.get(target), blockSize]);
    }
    if (samples.length) apply(width, samples);
  });
  const stop = () => {
    indices.clear();
    observer.disconnect();
  };
  try {
    for (let i = start; i < end; i++) {
      const node = children[i - start + 1];
      indices.set(node, i);
      observer.observe(node, {box: 'border-box'});
    }
  } catch (error) {
    stop();
    throw error;
  }
  return stop;
}

export function VirtualList({heights, itemKey = indexKey, renderRow, overscan = 2, measure = false}) {
  if (typeof measure !== 'boolean') throw new TypeError('measure는 불리언이어야 합니다');
  const id = 'spinon-list-' + useId();
  const initial = useMemo(() => ({heights, offsets: rowOffsets(heights)}), [heights, measure]);
  const [measured, setMeasured] = useState(null);
  const {offsets} = measured?.initial === initial ? measured : initial;
  const view = useRef({top: 0, height: 0});
  const [, refresh] = useState(0);
  const {top, height} = view.current;
  const {start, end, before, after} = visibleRows(offsets, top, height, overscan);
  const update = (top, height) => {
    view.current = {top, height};
    const next = visibleRows(offsets, top, height, overscan);
    if (next.start !== start || next.end !== end) refresh(value => value + 1);
  };
  useLayoutEffect(() => {
    if (!web) return;
    const sync = () => update(window.scrollY, window.innerHeight);
    sync();
    window.addEventListener('scroll', sync);
    window.addEventListener('resize', sync);
    return () => {
      window.removeEventListener('scroll', sync);
      window.removeEventListener('resize', sync);
    };
  }, [offsets, start, end, overscan]);

  const rows = [];
  const keys = new Set();
  for (let i = start; i < end; i++) {
    const key = String(itemKey(i));
    if (keys.has(key)) throw new TypeError('중복된 행 키입니다');
    keys.add(key);
    rows.push(h('div', measure ? {key} : {key, style: {height: heights[i]}}, renderRow(i)));
  }
  const rowKeys = measure && JSON.stringify([...keys]);
  useLayoutEffect(() => {
    if (!measure || start === end) {
      setMeasured(null);
      return;
    }
    return observeRows(id, start, end, (width, samples) => {
      setMeasured(previous => measuredRows(initial, previous, width, samples));
    });
  }, [measure, initial, id, start, end, rowKeys]);
  const props = web ? {} : {onViewportChange: update};
  if (measure) props.id = id;
  return h('div', props,
    h('div', {style: {height: before}}), rows, h('div', {style: {height: after}}));
}
