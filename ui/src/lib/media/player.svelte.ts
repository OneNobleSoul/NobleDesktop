// The song that plays and the moment it is at. Players report their position only now and then.
import { call } from '$lib/ipc';
import { lineAt, useLyrics } from '$lib/media/lyrics.svelte';
import { enabled } from '$lib/state/app.svelte';
import { useMedia, type MediaAt } from '$lib/widgets/data/sources';

interface Base { positionMs: number; durationMs: number; playing: boolean; at: number }

export function positionAt({ positionMs, durationMs, playing, at }: Base, now: number): number {
  const position = positionMs + (playing ? Math.max(0, now - at) : 0);
  return durationMs > 0 ? Math.min(durationMs, position) : position;
}

/** Milliseconds until the time or the lyric line changes. */
export const untilChange = (position: number, nextLine = Infinity): number => Math.max(20, Math.min(1000 - (position % 1000), nextLine - position)) + 5;

export type Song = ReturnType<typeof useSong>;

/** Call it while a component starts. The position only moves while `watched` is true. */
export function useSong(watched: () => boolean) {
  const live = useMedia(() => enabled('media'));
  const lyrics = useLyrics(() => live.value);
  /** The user jumped, and the player has not confirmed it yet. */
  let jump = $state.raw<{ from: MediaAt; positionMs: number; at: number }>();
  let now = $state.raw(Date.now());

  const base = $derived(jump?.from === live.value ? { ...live.value, positionMs: jump.positionMs, at: jump.at } : live.value);
  const position = $derived(positionAt(base, now));
  const line = $derived(lineAt(lyrics.value.lines, position));

  $effect(() => {
    if (!watched()) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const { lines } = lyrics.value;
    const from = base;
    const tick = () => {
      now = Date.now();
      if (!from.playing) return;
      const at = positionAt(from, now);
      timer = setTimeout(tick, untilChange(at, lines[lineAt(lines, at) + 1]?.at));
    };
    tick();
    return () => clearTimeout(timer);
  });

  return {
    get media() { return live.value; },
    get status() { return live.status; },
    get lyrics() { return lyrics.value; },
    get position() { return position; },
    get line() { return line; },
    async seek(positionMs: number): Promise<void> {
      jump = { from: live.value, positionMs, at: Date.now() };
      now = jump.at;
      try {
        await call('media_seek', { positionMs: Math.round(positionMs) });
      } catch (e) {
        jump = undefined;
        throw e;
      }
    },
  };
}
