<script lang="ts">
  // Kinds of files. The search field keeps the focus, Tab moves on to the next one.
  import { translator } from '$lib/state/i18n.svelte';
  import { FILTERS, type FileFilter } from './files';

  let { value, onchange }: { value: FileFilter; onchange: (filter: FileFilter) => void } = $props();
  const t = translator({
    label: ['Was gesucht wird', 'What to search for'],
    all: ['Alles', 'Everything'],
    files: ['Dateien', 'Files'],
    folder: ['Ordner', 'Folders'],
    image: ['Bilder', 'Pictures'],
    video: ['Videos', 'Videos'],
    audio: ['Musik', 'Music'],
    document: ['Dokumente', 'Documents'],
    key: ['{name}, Strg {n}', '{name}, Ctrl {n}'],
  });
</script>

<div>
  <span role="radiogroup" aria-label={t('label')}>
    {#each FILTERS as filter, i (filter)}
      <button
        type="button"
        role="radio"
        aria-checked={filter === value}
        aria-keyshortcuts="Control+{i + 1}"
        title={t('key', { name: t(filter), n: i + 1 })}
        tabindex="-1"
        onmousedown={(e) => e.preventDefault()}
        onclick={() => onchange(filter)}>{t(filter)}</button
      >
    {/each}
  </span>
  <kbd aria-hidden="true">Tab</kbd>
</div>

<style>
  div { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex: none; padding: 0 22px 10px 14px; }
  span { display: flex; gap: 2px; min-width: 0; }
  button { height: 28px; padding: 0 11px; border: 0; border-radius: min(var(--radius), 9px); background: transparent; color: var(--muted); font-size: 13px; font-weight: 600; white-space: nowrap; transition: background 0.15s, color 0.15s; }
  button:hover { color: var(--text); background: var(--hover); }
  button[aria-checked='true'] { background: rgb(var(--accent-rgb) / 0.22); color: var(--text); }
  kbd { font: inherit; font-size: 12.5px; font-weight: 700; color: var(--muted); }
</style>
