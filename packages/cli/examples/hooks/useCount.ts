import useStep from './useStep.js';

export function useCount() {
  const [count, advance] = useStep();
  const step: number = 1;
  return [count, () => advance(step)];
}
