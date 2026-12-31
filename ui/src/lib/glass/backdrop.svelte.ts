// One picture of the wallpaper for all surfaces of this window. Taken again every few seconds
// while the scene moves and at once when the wallpaper changes.
import { on } from '../ipc';
import { app, enabled } from '../state/app.svelte';
import type { Optics } from './materials';
import { soften, takeStill } from './picture';
import { sample, type Samples } from './samples';
import { monitorView, type Area } from './screen';

const REFRESH_MS = 5000;

interface Shot {
  still: HTMLCanvasElement;
  samples: Samples | null;
  /** Blurred copies by their optics. */
  soft: Map<string, HTMLCanvasElement>;
}

let shot = $state.raw<Shot>();
let paused = $state(false);
let hidden = $state(typeof document !== 'undefined' && document.hidden);
let calm = $state(false);
let users = 0;
let stop: (() => void) | undefined;

/** Position of this page on its monitor. Read it fresh, a window can move without an event. */
export function view(): Area {
  const monitors = app.env.monitors;
  const m = monitors.find((x) => Math.abs(x.width / x.scale - screen.width) < 2 && Math.abs(x.height / x.scale - screen.height) < 2) ?? monitors[0];
  const taskbar = m ? { x: (m.workX - m.x) / m.scale, y: (m.workY - m.y) / m.scale } : { x: 0, y: 0 };
  return monitorView(app.env.demo, taskbar);
}

export const backdrop = {
  /** Undefined until the first picture is there, or when NobleDesktop does not draw the wallpaper. */
  get shot(): Shot | undefined {
    return shot;
  },
  /** The still in the blur of a material. Drawn once and shared. */
  soft(current: Shot, optics: Optics): HTMLCanvasElement {
    const extra = app.settings.appearance.wallpaper.blur;
    const key = `${optics.blur}|${optics.saturate}|${extra}`;
    let picture = current.soft.get(key);
    if (!picture) {
      picture = soften(current.still, optics, extra, view().w);
      current.soft.set(key, picture);
    }
    return picture;
  },
  /** Keeps the picture up to date until the returned function is called. */
  use(): () => void {
    if (users++ === 0) stop = start();
    return () => {
      if (--users > 0) return;
      stop?.();
      stop = undefined;
      shot = undefined;
    };
  },
};

function start(): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let run = 0;

  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const onVisibility = () => (hidden = document.hidden);
  const onMotion = () => (calm = motion.matches);
  onVisibility();
  onMotion();
  document.addEventListener('visibilitychange', onVisibility);
  motion.addEventListener('change', onMotion);
  const off = on('visuals:paused', (value) => (paused = value));

  const stopEffects = $effect.root(() => {
    // Everything that changes the picture, as text, so other settings do not trigger a new one.
    const source = $derived(JSON.stringify([app.settings.appearance.wallpaper, app.settings.appearance.palette]));
    const moving = $derived(!paused && !calm && app.settings.appearance.wallpaper.kind === 'scene' && app.settings.appearance.wallpaper.speed > 0);
    $effect(() => {
      void source;
      const again = moving;
      if (!enabled('wallpaper')) {
        shot = undefined;
        return;
      }
      if (hidden) return;
      const mine = ++run;
      const take = async () => {
        const still = await takeStill(app.settings.appearance, view()).catch(() => null);
        if (mine !== run) return;
        if (still) shot = { still, samples: sample(still), soft: new Map() };
        if (again) timer = setTimeout(() => void take(), REFRESH_MS);
      };
      void take();
      return () => {
        run++;
        clearTimeout(timer);
      };
    });
  });

  return () => {
    stopEffects();
    off();
    document.removeEventListener('visibilitychange', onVisibility);
    motion.removeEventListener('change', onMotion);
  };
}
