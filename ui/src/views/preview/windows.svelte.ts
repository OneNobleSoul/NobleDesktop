// State of the simulated windows. The backend decides which exist, this page where they are.
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import { attempt } from '$lib/components/toast.svelte';
import { call } from '$lib/ipc';
import { live } from '$lib/tools/live';
import type { AppWindow, Rect } from '$lib/types';
import { firstPlace, HUB, reachable, restack, toFront } from './desktop';

export interface Frame {
  id: number;
  title: string;
  rect: Rect;
  maximized: boolean;
  focused: boolean;
  z: number;
  /** Missing for the hub. */
  window?: AppWindow;
}

export class Windows {
  list = $state.raw<AppWindow[]>([]);
  /** From back to front. */
  order = $state.raw<number[]>([]);
  hubOpen = $state(false);
  hubFront = $state(false);
  private readonly places = new SvelteMap<number, Rect>();
  private readonly maximized = new SvelteSet<number>();

  /** `whole` is the room of maximized windows, which may reach below the dock. */
  constructor(private readonly area: () => Rect, private readonly whole: () => Rect) {}

  watch(): () => void {
    return live('windows', () => call('windows_list'), (list) => this.accept(list));
  }
  private accept(list: AppWindow[]): void {
    this.list = list;
    this.order = restack(this.order, list);
    for (const w of list) if (!this.places.has(w.hwnd)) this.places.set(w.hwnd, firstPlace(w.hwnd, w.process, this.area()));
    if (list.some((w) => w.focused)) this.hubFront = false;
  }

  /** What is on the screen right now. The order of the list is stable, `z` says what is in front. */
  frames(programs: boolean): Frame[] {
    const frame = (id: number, title: string, focused: boolean, window?: AppWindow): Frame[] => {
      const maximized = this.maximized.has(id);
      const rect = maximized ? this.whole() : this.places.get(id);
      return rect ? [{ id, title, rect, maximized, focused, z: this.order.indexOf(id) + 1, window }] : [];
    };
    const open = programs ? this.list.filter((w) => !w.minimized).sort((a, b) => a.hwnd - b.hwnd) : [];
    return [...open.flatMap((w) => frame(w.hwnd, w.title, w.focused && !this.hubFront, w)), ...(this.hubOpen ? frame(HUB, 'NobleDesktop', this.hubFront) : [])];
  }

  move(id: number, x: number, y: number): void {
    const place = this.places.get(id);
    if (place && !this.maximized.has(id)) this.places.set(id, reachable({ ...place, x, y }, this.area()));
  }
  maximize(id: number): void {
    if (!this.maximized.delete(id)) this.maximized.add(id);
  }
  focus(id: number): void {
    if (id !== HUB) return void attempt(() => call('window_activate', { hwnd: id }));
    this.order = toFront(this.order, HUB);
    this.hubFront = true;
  }
  openHub(): void {
    if (!this.places.has(HUB)) this.places.set(HUB, firstPlace(HUB, '', this.area()));
    this.hubOpen = true;
    this.focus(HUB);
  }
  closeHub(): void {
    this.hubOpen = false;
    this.hubFront = false;
    this.order = this.order.filter((id) => id !== HUB);
  }
}
