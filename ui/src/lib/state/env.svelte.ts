// The monitors in `app.env`. The glass needs them to find its place on the wallpaper.
import { call, on } from '../ipc';
import { app, enabled } from './app.svelte';

/** The dock takes its edge a moment after it changed, and only then the other windows follow. */
const SETTLE_MS = 1200;

export async function refreshEnv(): Promise<void> {
  // The preview page plays the monitor and works out the free area itself.
  if (document.documentElement.dataset.view === 'preview') return;
  try {
    // Always a new object, so the glass is painted again when only the window has moved.
    app.env = await call('get_env');
  } catch (e) {
    console.error('get_env', e);
  }
}

/** Refreshes `app.env` when the work area or another monitor changes. Call it while a component is created. */
export function watchWorkArea(): void {
  // As text, because every save brings a new settings object.
  const reserved = $derived.by(() => {
    const { appearance, dock } = app.settings;
    return [appearance.dock.edge, appearance.dock.iconSize, enabled('dock'), dock.screens, dock.monitors.join('+'), dock.autohide, dock.reserve, dock.hideTaskbar].join();
  });
  $effect(() => {
    void reserved;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const later = () => {
      clearTimeout(timer);
      timer = setTimeout(() => void refreshEnv(), SETTLE_MS);
    };
    later();
    // Another resolution or a taskbar that moved. The DOM types do not know this event yet.
    const display = screen as Partial<EventTarget>;
    display.addEventListener?.('change', later);
    const off = on('monitors', later);
    return () => {
      clearTimeout(timer);
      off();
      display.removeEventListener?.('change', later);
    };
  });
}
