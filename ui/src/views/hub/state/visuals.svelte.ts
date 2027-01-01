import { on } from '$lib/ipc';

const browser = typeof document !== 'undefined';
let paused = $state(false);
let hidden = $state(browser && document.hidden);
let away = $state(browser && !document.hasFocus());

/** Live pictures in the hub stop when this says so: nobody looks, or the backend asked for a pause. */
export const visuals = {
  get stopped(): boolean {
    return paused || hidden || away;
  },
};

/** Keeps `visuals` up to date. Called once by the hub, returns the cleanup. */
export function watchVisuals(): () => void {
  const check = () => {
    hidden = document.hidden;
    away = !document.hasFocus();
  };
  document.addEventListener('visibilitychange', check);
  window.addEventListener('focus', check);
  window.addEventListener('blur', check);
  const off = on('visuals:paused', (value) => (paused = value));
  check();
  return () => {
    document.removeEventListener('visibilitychange', check);
    window.removeEventListener('focus', check);
    window.removeEventListener('blur', check);
    off();
  };
}

export const reducedMotion = (): boolean => matchMedia('(prefers-reduced-motion: reduce)').matches;
