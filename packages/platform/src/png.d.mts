export interface PngCache {
  load(path: string, options?: {signal?: AbortSignal}): Promise<string>;
  clear(): void;
}
export function createPngCache(origin: string): PngCache;
