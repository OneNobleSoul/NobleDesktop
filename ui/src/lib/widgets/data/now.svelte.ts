// The time for all clocks. Ticks right after the start of a second or minute and never drifts,
// because every tick reads the system clock again.
import { untrack } from 'svelte';
import { isPreview } from '../context';

export interface Now { readonly ms: number }

/** Upper limit of one wait. After sleep or a changed system time the clock is right again this soon. */
const MAX_WAIT = 10_000;

export const nextTick = (ms: number, step: number): number => Math.min(step - (ms % step) + 3, MAX_WAIT);

type UseNow = (active?: () => boolean) => Now;

function ticker(step: number): UseNow {
  let ms = $state.raw(Date.now());
  let users = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const tick = () => {
    const now = Date.now();
    if (Math.floor(now / step) !== Math.floor(ms / step)) ms = now;
    timer = setTimeout(tick, nextTick(now, step));
  };
  const visibility = () => {
    clearTimeout(timer);
    if (!document.hidden) tick();
  };
  const live: Now = { get ms() { return ms; } };

  return (active) => {
    const on = $derived(!active || active());
    $effect(() => {
      if (!on) return;
      if (users++ === 0) {
        document.addEventListener('visibilitychange', visibility);
        // It reads the time it sets, and a tick must not start the ticker again.
        untrack(visibility);
      }
      return () => {
        if (--users > 0) return;
        document.removeEventListener('visibilitychange', visibility);
        clearTimeout(timer);
      };
    });
    return live;
  };
}

const seconds = ticker(1000);
export const useMinutes = ticker(60_000);
/** Previews get by with one tick per minute. `active` stops the ticking while nothing needs it. */
export const useSeconds: UseNow = (active) => (isPreview() ? useMinutes() : seconds(active));
