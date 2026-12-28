export type SafeArea = Readonly<{top: number; right: number; bottom: number; left: number}>;
export type PlatformState =
  | Readonly<{platform: 'android' | 'ios'; active: boolean; safeArea: SafeArea; keyboardHeight: number}>
  | Readonly<{platform: 'web'; active: boolean; safeArea: null; keyboardHeight: null}>;
export function getPlatformState(): PlatformState;
export function subscribePlatformState(run: (state: PlatformState) => void): () => void;
