import type { HubPage } from '$lib/types';

interface HubState {
  page: HubPage;
  /** Open tab per page, so a page comes back the way it was left. */
  tabs: Partial<Record<HubPage, string>>;
  /** Section that should scroll into view once it is mounted. */
  section: string | null;
  /** Look the looks page should put on stage. */
  look: string | null;
  /** Note the notes page should open. */
  note: string | null;
  searching: boolean;
  maximized: boolean;
  /** Somebody wants to close the window, but not everything is saved. */
  closing: boolean;
}

export const hub = $state<HubState>({ page: 'looks', tabs: {}, section: null, look: null, note: null, searching: false, maximized: false, closing: false });

export function open(page: HubPage, target: { tab?: string; section?: string; look?: string; note?: string } = {}): void {
  if (target.tab) hub.tabs[page] = target.tab;
  hub.look = target.look ?? null;
  hub.note = target.note ?? null;
  hub.section = target.section ?? null;
  hub.page = page;
  hub.searching = false;
}
