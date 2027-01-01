<script lang="ts">
  // Results of the calculator and the toolbox. Every row copies its value.
  import Check from '@lucide/svelte/icons/check';
  import Copy from '@lucide/svelte/icons/copy';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { ToolResult, ToolRow } from '$lib/tools/toolbox';

  interface Props {
    result: ToolResult;
    /** Index of the row chosen with the keyboard, -1 for none. */
    selected?: number;
    copied: string | null;
    oncopy: (row: ToolRow, index: number) => void;
    onselect?: (index: number) => void;
  }
  let { result, selected = -1, copied, oncopy, onselect }: Props = $props();
  const t = translator({ copy: ['{label} kopieren', 'Copy {label}'], copied: ['Kopiert', 'Copied'] });
  /** One short result deserves a large type size. */
  const hero = $derived(result.rows.length <= 2 && result.rows.every((r) => r.value.length <= 24 && !r.value.includes('\n')));
</script>

<div class={['answer', { hero }]}>
  {#each result.rows as row, i (i)}
    <button
      type="button"
      class={{ selected: i === selected }}
      id="answer-{i}"
      aria-label={t('copy', { label: local(row.label) })}
      onclick={() => oncopy(row, i)}
      onpointermove={(e) => selected !== i && (e.movementX || e.movementY) && onselect?.(i)}
    >
      <span class="label">{local(row.label)}</span>
      <span class="value">{#if row.swatch}<i style:background={row.swatch}></i>{/if}{row.value}</span>
      <span class="copy">{#if copied === `answer-${i}`}<Check /><span role="status">{t('copied')}</span>{:else}<Copy />{/if}</span>
    </button>
  {/each}
  {#if result.error}<p role="alert">{local(result.error)}</p>{/if}
  {#if result.note}<p>{local(result.note)}</p>{/if}
</div>

<style>
  .answer { display: grid; gap: 1px; }
  button { display: grid; grid-template-columns: 132px minmax(0, 1fr) auto; align-items: baseline; gap: 12px; width: 100%; padding: 8px 12px; border: 0; border-radius: min(var(--radius), 12px); background: transparent; text-align: left; }
  button:hover { background: var(--hover); }
  .selected, .selected:hover { background: rgb(var(--accent-rgb) / 0.18); }
  .label { color: var(--muted); font-size: 13px; }
  .value { max-height: 190px; overflow: auto; font: 500 13.5px/1.5 'JetBrains Mono Variable', 'Cascadia Code', monospace; white-space: pre-wrap; overflow-wrap: anywhere; user-select: text; }
  .copy { display: flex; align-items: center; gap: 6px; align-self: center; color: var(--muted); font-size: 13px; opacity: 0; }
  .copy :global(svg) { width: 16px; height: 16px; }
  .copy:has([role='status']) { color: var(--accent); }
  button:hover .copy, .selected .copy, button:focus-visible .copy, .copy:has([role='status']) { opacity: 1; }
  i { display: inline-block; width: 13px; height: 13px; margin-right: 9px; border-radius: 4px; vertical-align: -2px; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.3); }
  p { padding: 6px 12px; color: var(--muted); font-size: 13.5px; }
  .hero button { grid-template-columns: minmax(0, 1fr) auto; row-gap: 0; padding: 10px 12px 12px; }
  .hero .label { grid-column: 1; }
  .hero .value { grid-column: 1; font: 650 32px/1.15 var(--font-display); font-variant-numeric: tabular-nums; }
  .hero .copy { grid-area: 1 / 2 / 3; }
</style>
