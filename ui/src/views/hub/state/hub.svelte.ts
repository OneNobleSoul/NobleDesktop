import type { HubPage } from '$lib/types';

interface HubState {
  page: HubPage;
  /** Open tab per page, so a page comes back the way it was left. */
  tabs: Partial<Record<HubPage, string>>;
  /** Section that should scroll into view once it is mounted. */
  section: string | null;
  /** Look the looks page should put on stage. */
  look: string | null;
  searching: boolean;
}

export const hub = $state<HubState>({ page: 'looks', tabs: {}, section: null, look: null, searching: false });

export function open(page: HubPage, target: { tab?: string; section?: string; look?: string } = {}): void {
  if (target.tab) hub.tabs[page] = target.tab;
  hub.look = target.look ?? null;
  hub.section = target.section ?? null;
  hub.page = page;
  hub.searching = false;
}
