import type { ModuleId } from '$lib/types';

export const TABS = ['call', 'music', 'sound', 'focus', 'tasks', 'clipboard', 'shelf'] as const;
export type Tab = (typeof TABS)[number];

/** Tasks belong to no module, they are always there. */
const MODULE: Partial<Record<Tab, ModuleId>> = { music: 'media', sound: 'mixer', focus: 'focus', clipboard: 'clipboard', shelf: 'shelf' };

export function tabsFor(enabled: (module: ModuleId) => boolean, inCall: boolean): Tab[] {
  return TABS.filter((tab) => (tab === 'call' ? inCall : !MODULE[tab] || enabled(MODULE[tab])));
}

/** The tab to show: the last one, or the first one if that is gone. */
export const pick = (tabs: readonly Tab[], last: string): Tab => tabs.find((tab) => tab === last) ?? tabs[0]!;

/** The tab an arrow key leads to, round in a circle. */
export function step(tabs: readonly Tab[], from: Tab, key: string): Tab | undefined {
  const at = tabs.indexOf(from);
  const to = { ArrowDown: at + 1, ArrowRight: at + 1, ArrowUp: at - 1, ArrowLeft: at - 1, Home: 0, End: -1 }[key];
  return to === undefined ? undefined : tabs.at(to % tabs.length);
}

const KEY = 'noble.island.tab';

/** The storage of the browser can be blocked or full. Then the island forgets the tab, nothing more. */
export function lastTab(): string {
  try {
    return localStorage.getItem(KEY) ?? '';
  } catch {
    return '';
  }
}
export function remember(tab: Tab): void {
  try {
    localStorage.setItem(KEY, tab);
  } catch {
    // See above.
  }
}
