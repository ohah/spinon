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

export type PickedFile =
  | Readonly<{status: 'selected'; file: File}>
  | Readonly<{status: 'unavailable' | 'cancelled' | 'too-large'; file: null}>;
export function subscribePickedFile(run: (result: PickedFile) => void): () => void;
export function fileButton(): {id: 'spinon-file-picker'; onClick: () => void};
export function fileInput(): {
  type: 'file';
  onChange(event: {currentTarget: HTMLInputElement}): Promise<void>;
  ref(element: HTMLInputElement | null): (() => void) | void;
};
