<script lang="ts">
  // Icons of a simulated desktop. Double click or Enter opens the matching page of the hub.
  import { translator } from '$lib/state/i18n.svelte';
  import type { HubPage } from '$lib/types';

  let { onopen }: { onopen: (page: HubPage) => void } = $props();
  const t = translator({
    label: ['Symbole auf dem Desktop', 'Icons on the desktop'],
    disk: ['Dieser PC', 'This PC'],
    cleanup: ['Papierkorb', 'Recycle Bin'],
    capture: ['Aufnahmen', 'Recordings'],
    looks: ['Looks', 'Looks'],
    notes: ['Ideen.txt', 'Ideas.txt'],
  });
  const icons = ['disk', 'cleanup', 'capture', 'looks', 'notes'] as const;
  let selected = $state<HubPage | null>(null);
  let list = $state<HTMLElement>();

  function keys(e: KeyboardEvent, i: number): void {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (e.key === 'Enter') onopen(icons[i]!);
    else if (step) list?.querySelectorAll('button')[i + step]?.focus();
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onpointerdown={(e) => !list?.contains(e.target as Node) && (selected = null)} />

<div class="icons" role="group" aria-label={t('label')} bind:this={list}>
  {#each icons as id, i (id)}
    <button type="button" class={{ selected: selected === id }} onclick={() => (selected = id)} onfocus={() => (selected = id)} ondblclick={() => onopen(id)} onkeydown={(e) => keys(e, i)}>
      <svg viewBox="0 0 48 48" aria-hidden="true">
        {#if id === 'disk'}
          <rect x="5" y="8" width="38" height="26" rx="3" fill="#e9eef5" /><rect x="8" y="11" width="32" height="20" rx="1" fill="#3f78c9" />
          <path d="M8 31 25 11h15v20z" fill="#5c95e2" /><path d="M18 34h12l2 6H16z" fill="#c3ccd8" />
        {:else if id === 'cleanup'}
          <path d="M11 13h26l-3 28a3 3 0 0 1-3 3H17a3 3 0 0 1-3-3z" fill="#dfe8f2" fill-opacity=".92" />
          <path d="m18 19 1 19M24 19v19M30 19l-1 19" stroke="#93a6bd" stroke-width="2" stroke-linecap="round" /><path d="M9 11h30" stroke="#f5f8fb" stroke-width="4" stroke-linecap="round" />
        {:else if id === 'notes'}
          <path d="M11 6h18l9 9v24a3 3 0 0 1-3 3H11z" fill="#f7f9fb" /><path d="m29 6 9 9h-7a2 2 0 0 1-2-2z" fill="#cbd5e0" />
          <path d="M17 22h15M17 28h15M17 34h9" stroke="#8fa0b5" stroke-width="2.2" stroke-linecap="round" />
        {:else}
          <path d="M5 13a3 3 0 0 1 3-3h10l5 5h17a3 3 0 0 1 3 3v3H5z" fill="#d99a28" /><rect x="5" y="18" width="38" height="22" rx="3" fill="#f6c453" />
          {#if id === 'capture'}<path d="M20 24v10l9-5z" fill="#a86c12" />{:else}<circle cx="21" cy="29" r="4" fill="#a86c12" /><circle cx="28" cy="29" r="4" fill="#a86c12" fill-opacity=".55" />{/if}
        {/if}
      </svg>
      <span>{t(id)}</span>
    </button>
  {/each}
</div>

<style>
  .icons { position: absolute; display: grid; gap: 6px; }
  button { display: grid; justify-items: center; gap: 4px; width: 84px; padding: 8px 4px 6px; border: 1px solid transparent; border-radius: 6px; background: none; color: #fff; }
  button:hover { background: rgb(255 255 255 / 0.12); }
  button:focus-visible { outline-color: #fff; outline-offset: 0; }
  .selected { background: rgb(255 255 255 / 0.2); border-color: rgb(255 255 255 / 0.28); }
  svg { width: 44px; height: 44px; filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.35)); }
  /* Windows writes the labels like this on any wallpaper. */
  span { max-width: 100%; font: 500 12.5px/1.25 'Segoe UI Variable', 'Segoe UI', var(--font); text-shadow: 0 0 3px rgb(0 0 0 / 0.85), 0 1px 2px rgb(0 0 0 / 0.9); overflow-wrap: anywhere; }
</style>
