<script lang="ts" module>
  export interface Action {
    /** Like `Ctrl+Enter`. */
    keys: string;
    label: string;
    title?: string;
    /** Shown for a moment after it worked. */
    done?: string | false;
    run: () => void;
  }
</script>

<script lang="ts">
  // What the keys do with the selected result. Every hint is a button as well.
  import Check from '@lucide/svelte/icons/check';
  import { locale } from '$lib/state/i18n.svelte';
  import { keyNames } from '../panel';

  let { actions }: { actions: Action[] } = $props();
</script>

<footer>
  {#each actions as a (a.keys)}
    <button type="button" title={a.title} aria-keyshortcuts={a.keys.replace('Ctrl', 'Control')} onmousedown={(e) => e.preventDefault()} onclick={a.run}>
      {#if a.done}<span class="done" role="status"><Check />{a.done}</span>{:else}<kbd>{keyNames(a.keys, locale.current)}</kbd>{a.label}{/if}
    </button>
  {/each}
</footer>

<style>
  footer { display: flex; align-items: center; gap: 2px; flex: none; height: 44px; padding: 0 12px; border-top: 1px solid var(--line); overflow: hidden; }
  button { display: flex; align-items: center; gap: 7px; height: 28px; padding: 0 9px; border: 0; border-radius: min(var(--radius), 8px); background: transparent; color: var(--muted); font-size: 12.5px; white-space: nowrap; }
  button:hover { background: var(--hover); color: var(--text); }
  kbd { font: inherit; font-weight: 700; color: var(--text); }
  .done { display: flex; align-items: center; gap: 5px; color: var(--accent); font-weight: 650; }
  .done :global(svg) { width: 14px; height: 14px; }
</style>
