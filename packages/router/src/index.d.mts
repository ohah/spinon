export type Location = Readonly<{
  pathname: string;
  search: string;
  hash: string;
  href: string;
  key: string;
}>;
export interface Router {
  current(): Location;
  canBack(): boolean;
  push(to: string): Location;
  replace(to: string): Location;
  back(): boolean;
  subscribe(callback: (location: Location) => void): () => void;
  close(): void;
}
export class RouterError extends Error {
  constructor(code: string, message: string);
  readonly code: string;
}
export function createMemoryRouter(options: {routes: readonly string[]; initial?: string; links?: {notFound: string}}): Router;
export interface BrowserHost {
  readonly history: {
    readonly length: number;
    readonly state: unknown;
    pushState(state: unknown, title: string, href: string): void;
    replaceState(state: unknown, title: string, href: string): void;
    back(): void;
  };
  readonly location: {pathname: string; search: string; hash: string};
  addEventListener(type: 'popstate', listener: (event: {state: unknown}) => void): void;
  removeEventListener(type: 'popstate', listener: (event: {state: unknown}) => void): void;
}
export function createBrowserRouter(options: {routes: readonly string[]; browser?: BrowserHost}): Router;
