<script lang="ts">
  import Folder from '@lucide/svelte/icons/folder';
  import Globe from '@lucide/svelte/icons/globe';
  import type { WorkspaceEntry } from '$lib/types';
  import AppIcon from '../../parts/AppIcon.svelte';

  interface Props extends Pick<WorkspaceEntry, 'kind' | 'name' | 'target'> { size?: number }
  let { kind, name, target, size = 30 }: Props = $props();
</script>

{#if kind === 'app'}
  <AppIcon {name} {target} {size} />
{:else}
  <span class="icon" style:width="{size}px" style:height="{size}px" aria-hidden="true">{#if kind === 'folder'}<Folder />{:else}<Globe />{/if}</span>
{/if}

<style>
  .icon { display: grid; place-items: center; flex: none; color: var(--accent); }
  .icon :global(svg) { width: 82%; height: 82%; }
</style>
