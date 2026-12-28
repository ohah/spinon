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

type DataState = {
  initialized: boolean;
  navigation: { state: string };
  location: Omit<Location, 'href'> & { state: unknown };
};
export interface ReactRouterPort {
  state: DataState;
  navigate(delta: number): Promise<void>;
  navigate(to: string, options: { replace: boolean; state: Record<string, number> }): Promise<void>;
  subscribe(callback: (state: DataState) => void): () => void;
}
export interface RouterLinkClick {
  defaultPrevented: boolean;
  button: number;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
  currentTarget: { target: string; hasAttribute(name: string): boolean };
  preventDefault(): void;
}
export interface ReactRouterConnection {
  current(): Location;
  canBack(): boolean;
  push(to: string): Promise<void>;
  replace(to: string): Promise<void>;
  back(): boolean;
  link(to: string, options?: {replace?: boolean}): Readonly<{href: string; onClick(event?: RouterLinkClick): void}>;
  close(): void;
}
export function connectReactRouter(router: ReactRouterPort, options: {
  routes: readonly string[];
  links?: {notFound: string};
  onError(error: unknown): void;
}): ReactRouterConnection;

type VueValue = Readonly<Location & { canBack: boolean }>;
type VueTarget = {
  path: string;
  query: Record<string, string | null | (string | null)[]>;
  hash: string;
  state: { __spinon_vue_v1: { key: string; depth: number; href: string } };
};
export interface VueRouterPort {
  options: {history: {readonly location: string; readonly state: unknown; listen(fn: () => void): () => void}};
  resolve(to: string): {fullPath: string; matched: readonly unknown[]} & Omit<VueTarget, 'state'>;
  afterEach(fn: (to: {fullPath: string}, from: unknown, failure?: unknown) => void): () => void;
  onError(fn: (error: unknown) => void): () => void;
  push(to: VueTarget): Promise<unknown>;
  replace(to: VueTarget): Promise<unknown>;
  back(): void;
}
export interface VueRouterConnection {
  readonly ready: Promise<VueValue>;
  current(): VueValue;
  canBack(): boolean;
  push(to: string): Promise<boolean>;
  replace(to: string): Promise<boolean>;
  back(): boolean;
  link(to: string): Readonly<{href: string; onClick(event?: MouseEvent): void}>;
  subscribe(run: (route: VueValue) => void): () => void;
  close(): void;
}
export function connectVueRouter(router: VueRouterPort, options: {
  routes: readonly string[];
  links?: {notFound: string};
  onError(error: unknown): void;
}): VueRouterConnection;
