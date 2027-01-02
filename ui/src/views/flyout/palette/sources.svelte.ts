// Collects everything the palette can find. Loaded fresh each time the palette opens.
import TextQuote from '@lucide/svelte/icons/text-quote';
import Wrench from '@lucide/svelte/icons/wrench';
import { call, type Commands, type Result } from '$lib/ipc';
import { oneLine, snippets, type TextSnippet } from '$lib/snippets/store';
import { app, enabled } from '$lib/state/app.svelte';
import { local, translator } from '$lib/state/i18n.svelte';
import { live } from '$lib/tools/live';
import { toolbox, type Tool } from '$lib/tools/toolbox';
import type { Appointment, AppWindow, DiscreetState, FocusState, Look, StartApp, TurboState, Workspace } from '$lib/types';
import { addDays, isoDay } from '$lib/widgets/data/calendar';
import { pages } from '../../hub/pages';
import { actions } from './actions';
import type { PaletteItem } from './items';

const t = translator({ copy: ['Kopieren', 'Copy'] });

export class Sources {
  private apps = $state.raw<StartApp[]>([]);
  private windows = $state.raw<AppWindow[]>([]);
  private looks = $state.raw<Look[]>([]);
  private focus = $state.raw<FocusState | null>(null);
  private turbo = $state.raw<TurboState | null>(null);
  private discreet = $state.raw<DiscreetState | null>(null);
  private workspaces = $state.raw<Workspace[]>([]);
  private appointments = $state.raw<Appointment[]>([]);
  private snippets = $state.raw<TextSnippet[]>([]);

  /** Resolves when programs, windows, looks and text snippets were loaded once. Never rejects. */
  settled: Promise<unknown> = Promise.resolve();

  constructor(
    private readonly openTool: (tool: Tool) => void,
    private readonly insert: (snippet: TextSnippet, how: 'ask' | 'copy') => Promise<unknown>,
  ) {}

  /** Returns a function that stops listening. */
  start(): () => void {
    // One failing source must not empty the others.
    const load = <C extends keyof Commands>(name: C, work: Promise<Result<C>>, set: (value: Result<C>) => void) =>
      work.then(set, (e: unknown) => console.info(name, e));
    this.settled = Promise.all([
      load('apps_list', call('apps_list'), (v) => this.setApps(v)),
      load('windows_list', call('windows_list'), (v) => this.setWindows(v)),
      load('list_looks', call('list_looks'), (v) => this.setLooks(v)),
      snippets.list().then((v) => this.setSnippets(v), (e: unknown) => console.info('snippets', e)),
    ]);
    if (enabled('calendar')) {
      const today = new Date();
      // Late in the evening the next one can be tomorrow.
      void load('calendar_events', call('calendar_events', { from: isoDay(today), to: isoDay(addDays(today, 2)) }), (v) => this.setAppointments(v));
    }
    const stops = [
      live('focus', () => call('focus_state'), (v) => this.setFocus(v)),
      live('turbo', () => call('turbo_state'), (v) => this.setTurbo(v)),
      live('discreet', () => call('discreet_state'), (v) => this.setDiscreet(v)),
      live('workspaces', () => call('workspaces_list'), (v) => this.setWorkspaces(v)),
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
  private setDiscreet(v: DiscreetState): void {
    this.discreet = v;
  }
  private setWorkspaces(v: Workspace[]): void {
    this.workspaces = v;
  }
  private setAppointments(v: Appointment[]): void {
    this.appointments = v;
  }
  private setSnippets(v: TextSnippet[]): void {
    this.snippets = v;
  }

  readonly items: PaletteItem[] = $derived([
    ...this.windows.map((w): PaletteItem => ({
      id: `window:${w.exe}`, kind: 'window', name: w.title || w.process, detail: w.process.replace(/\.exe$/i, ''), icon: { app: w.exe }, run: () => call('window_activate', { hwnd: w.hwnd }),
    })),
    ...this.apps.map((a): PaletteItem => ({ id: `app:${a.id}`, kind: 'app', name: a.name, icon: { app: a.target }, run: () => call('app_launch', { target: a.target }) })),
    ...actions({ focus: this.focus, turbo: this.turbo, looks: this.looks, discreet: this.discreet, workspaces: this.workspaces, appointments: this.appointments }),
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
    ...this.snippets.map((s): PaletteItem => ({
      id: `snippet:${s.id}`, kind: 'snippet', name: s.title, detail: oneLine(s.text), keywords: `${s.keywords} baustein textbaustein snippet ${s.text.slice(0, 300)}`, icon: { glyph: TextQuote },
      run: () => this.insert(s, 'ask'), second: { label: t('copy'), run: () => this.insert(s, 'copy') },
    })),
  ]);

  /** Programs people have pinned, offered before anything is typed. */
  get pinnedIds(): string[] {
    return app.settings.dock.pinned.map((p) => `app:${p.id}`);
  }
}
