import type { HubPage } from '$lib/types';
import { hub } from '../state/hub.svelte';

/** Open tab of a page. Falls back to the first one when the stored tab does not exist. */
export function openTab<T extends string>(page: HubPage, tabs: readonly { id: T }[]): T {
  const stored = hub.tabs[page];
  return tabs.find((x) => x.id === stored)?.id ?? tabs[0]!.id;
}
