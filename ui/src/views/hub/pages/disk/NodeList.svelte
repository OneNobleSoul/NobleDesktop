<script lang="ts">
  import Ellipsis from '@lucide/svelte/icons/ellipsis';
  import FileIcon from '@lucide/svelte/icons/file';
  import Folder from '@lucide/svelte/icons/folder';
  import FolderOpen from '@lucide/svelte/icons/folder-open';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatBytes, translator } from '$lib/state/i18n.svelte';
  import type { DiskNode } from '$lib/types';
  import { percent } from '../../util/format';
  import { REST } from './paths';

  interface Props { nodes: DiskNode[]; total: number; hovered: string | null; onhover: (path: string | null) => void; onopen: (node: DiskNode) => void }
  let { nodes, total, hovered, onhover, onopen }: Props = $props();
  const t = translator({ list: ['Größte Einträge', 'Largest entries'], rest: ['Alles Kleinere', 'Everything smaller'], reveal: ['{name} im Explorer zeigen', 'Show {name} in Explorer'] });
</script>

<ul aria-label={t('list')} onpointerleave={() => onhover(null)}>
  {#each nodes as node (node.path)}
    {const rest = $derived(node.name === REST)}
    <li class={{ hot: hovered === node.path }} onpointerenter={() => onhover(node.path)}>
      <button type="button" class={{ rest, file: !node.isDir }} disabled={!node.isDir || rest} onclick={() => onopen(node)}>
        {#if rest}<Ellipsis />{:else if node.isDir}<Folder />{:else}<FileIcon />{/if}
        <span>{rest ? t('rest') : node.name}</span>
        <b>{formatBytes(node.bytes)}</b>
        <small>{percent(node.bytes / total)}</small>
      </button>
      {#if !rest}<IconButton size={28} label={t('reveal', { name: node.name })} onclick={() => void attempt(() => call('reveal_path', { path: node.path }))}><FolderOpen /></IconButton>{/if}
    </li>
  {/each}
</ul>

<style>
  ul { height: clamp(320px, calc(100vh - 330px), 720px); margin: 0; padding: 0; list-style: none; overflow-y: auto; }
  li { position: relative; border-radius: var(--r-small); }
  li + li { margin-top: 2px; }
  li.hot { background: var(--hover); }
  li > :global(.icon) { position: absolute; right: 6px; top: 8px; opacity: 0; background: var(--surface); }
  li:hover > :global(.icon), li > :global(.icon:focus-visible) { opacity: 1; }
  button { display: grid; grid-template-columns: 18px minmax(0, 1fr) auto; align-items: center; gap: 0 12px; width: 100%; padding: 6px 12px; border: 0; border-radius: var(--r-small); background: transparent; color: var(--text); text-align: left; }
  button > :global(svg) { grid-row: span 2; width: 18px; height: 18px; color: var(--accent); stroke-width: 1.8; }
  .file > :global(svg) { color: var(--accent2); }
  .rest > :global(svg) { color: var(--muted); }
  span { font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { font-weight: 600; font-variant-numeric: tabular-nums; }
  small { grid-column: 2; color: var(--muted); font-size: 12.5px; }
</style>
