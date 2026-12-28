export type SafeArea = Readonly<{top: number; right: number; bottom: number; left: number}>;
export type PlatformState =
  | Readonly<{platform: 'android' | 'ios'; active: boolean; safeArea: SafeArea; keyboardHeight: number}>
  | Readonly<{platform: 'web'; active: boolean; safeArea: null; keyboardHeight: null}>;
export function getPlatformState(): PlatformState;
export function subscribePlatformState(run: (state: PlatformState) => void): () => void;

export type PlatformAction =
  | Readonly<{action: 'selection'; status: 'requested' | 'unavailable'}>
  | Readonly<{action: 'camera'; status: 'unavailable' | 'granted' | 'denied' | 'restricted'}>;
export function platformButton(action: PlatformAction['action']): {id: string; onClick: () => void};
export function subscribePlatformAction(run: (result: PlatformAction) => void): () => void;
