// Collects everything the palette can find. Loaded fresh each time the palette opens.
import Wrench from '@lucide/svelte/icons/wrench';
import { call, type Commands, type Result } from '$lib/ipc';
import { app } from '$lib/state/app.svelte';
import { local } from '$lib/state/i18n.svelte';
import { live } from '$lib/tools/live';
import { toolbox, type Tool } from '$lib/tools/toolbox';
import type { AppWindow, FocusState, Look, StartApp, TurboState } from '$lib/types';
import { pages } from '../../hub/pages';
import { actions } from './actions';
import type { PaletteItem } from './items';

export class Sources {
  private apps = $state.raw<StartApp[]>([]);
  private windows = $state.raw<AppWindow[]>([]);
  private looks = $state.raw<Look[]>([]);
  private focus = $state.raw<FocusState | null>(null);
  private turbo = $state.raw<TurboState | null>(null);

  /** Resolves when programs, windows and looks were loaded once. Never rejects. */
  settled: Promise<unknown> = Promise.resolve();

  constructor(private readonly openTool: (tool: Tool) => void) {}

  /** Returns a function that stops listening. */
  start(): () => void {
    // One failing source must not empty the others.
    const load = <C extends keyof Commands>(name: C, work: Promise<Result<C>>, set: (value: Result<C>) => void) =>
      work.then(set, (e: unknown) => console.info(name, e));
    this.settled = Promise.all([
      load('apps_list', call('apps_list'), (v) => this.setApps(v)),
      load('windows_list', call('windows_list'), (v) => this.setWindows(v)),
      load('list_looks', call('list_looks'), (v) => this.setLooks(v)),
    ]);
    const stops = [
      live('focus', () => call('focus_state'), (v) => this.setFocus(v)),
      live('turbo', () => call('turbo_state'), (v) => this.setTurbo(v)),
    ];
    return () => stops.forEach((stop) => stop());
  }

  private setApps(v: StartApp[]): void {
    this.apps = v;
  }
  private setWindows(v: AppWindow[]): void {
    this.windows = v;
  }
  private setLooks(v: Look[]): void {
    this.looks = v;
  }
  private setFocus(v: FocusState): void {
    this.focus = v;
  }
  private setTurbo(v: TurboState): void {
    this.turbo = v;
  }

  readonly items: PaletteItem[] = $derived([
    ...this.windows.map((w): PaletteItem => ({
      id: `window:${w.exe}`, kind: 'window', name: w.title || w.process, detail: w.process.replace(/\.exe$/i, ''), icon: { app: w.exe }, run: () => call('window_activate', { hwnd: w.hwnd }),
    })),
    ...this.apps.map((a): PaletteItem => ({ id: `app:${a.id}`, kind: 'app', name: a.name, icon: { app: a.target }, run: () => call('app_launch', { target: a.target }) })),
    ...actions({ focus: this.focus, turbo: this.turbo, looks: this.looks }),
    ...this.looks.map((l): PaletteItem => ({
      id: `look:${l.id}`, kind: 'look', name: local(l.name), detail: local(l.description), icon: { look: l.appearance.palette }, changesLook: true,
      run: () => call('apply_look', { id: l.id, keep: [] }),
    })),
    ...pages.map((p): PaletteItem => ({ id: `page:${p.id}`, kind: 'page', name: local(p.name), keywords: p.id === 'looks' ? 'hub design theme thema' : 'hub', icon: { glyph: p.icon }, run: () => call('open_hub', { page: p.id }) })),
    ...toolbox.map((tool): PaletteItem => ({
      id: `tool:${tool.id}`, kind: 'tool', name: local(tool.name), keywords: `${tool.keywords} ${tool.prefixes.join(' ')}`, icon: { glyph: Wrench },
      run: () => {
        this.openTool(tool);
        return 'stay';
      },
    })),
  ]);

  /** Programs people have pinned, offered before anything is typed. */
  get pinnedIds(): string[] {
    return app.settings.dock.pinned.map((p) => `app:${p.id}`);
  }
}
