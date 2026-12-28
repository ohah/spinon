import type { Location, Router } from './index.mjs';

export type RouteValue = Readonly<Location & { canBack: boolean }>;
export function routeStore(router: Router): {
  subscribe(run: (value: RouteValue) => void): () => void;
};
export function routeLink(router: Router, to: string, options?: {replace?: boolean}): (event?: MouseEvent) => void;
