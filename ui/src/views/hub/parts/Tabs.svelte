<script lang="ts" generics="T extends string">
  // Tabs inside a page. The open tab is remembered in `hub.tabs`.
  import type { HubPage } from '$lib/types';
  import { hub } from '../state/hub.svelte';

  interface Props { page: HubPage; label: string; tabs: { id: T; label: string }[]; current: T }
  let { page, label, tabs, current }: Props = $props();

  function key(e: KeyboardEvent): void {
    const step = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (!step) return;
    e.preventDefault();
    const next = (tabs.findIndex((x) => x.id === current) + step + tabs.length) % tabs.length;
    hub.tabs[page] = tabs[next]!.id;
    ((e.currentTarget as HTMLElement).children[next] as HTMLElement).focus();
  }
</script>

<div role="tablist" aria-label={label} tabindex="-1" onkeydown={key}>
  {#each tabs as tab (tab.id)}
    <button type="button" role="tab" aria-selected={tab.id === current} tabindex={tab.id === current ? 0 : -1} onclick={() => (hub.tabs[page] = tab.id)}>{tab.label}</button>
  {/each}
</div>

<style>
  div { display: flex; flex-wrap: wrap; gap: 4px 24px; box-shadow: inset 0 -1px var(--line); }
  button { position: relative; height: 40px; padding: 0; border: 0; background: transparent; color: var(--muted); font-size: 15px; font-weight: 600; }
  button:hover { color: var(--text); }
  button[aria-selected='true'] { color: var(--text); }
  button[aria-selected='true']::after { content: ''; position: absolute; inset: auto 0 0; height: 3px; border-radius: 3px 3px 0 0; background: var(--accent); }
  /* The settings have eight tabs, and they should stay in one row in a small window. */
  @container sheet (max-width: 860px) {
    div { column-gap: 12px; }
    button { font-size: 14px; }
  }
</style>
