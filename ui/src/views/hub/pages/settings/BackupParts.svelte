<script lang="ts">
  // The parts of a backup to choose from, with number and size. Used by both dialogs.
  import { tick } from 'svelte';
  import { formatBytes, local } from '$lib/state/i18n.svelte';
  import type { BackupPart, BackupPartInfo } from '$lib/types';
  import { backupPartNames } from '../../names';
  import Check from '../../parts/Check.svelte';
  import { counted } from './backup';

  interface Props { parts: BackupPartInfo[]; /** Parts that stay out. */ left: BackupPart[] }
  let { parts, left = $bindable() }: Props = $props();
  let list: HTMLUListElement;

  // The dialog was there before the list, so the focus is still on one of its buttons.
  $effect(() => void tick().then(() => list.querySelector<HTMLElement>('[role=checkbox]')?.focus()));
</script>

<ul bind:this={list}>
  {#each parts as part (part.id)}
    <li>
      <label>
        <Check checked={!left.includes(part.id)} label={local(backupPartNames[part.id])} onchange={(on) => (left = on ? left.filter((id) => id !== part.id) : [...left, part.id])} />
        <span>{local(backupPartNames[part.id])}<small>{part.id === 'settings' ? '' : `${counted(part)}, `}{formatBytes(part.bytes)}</small></span>
      </label>
    </li>
  {/each}
</ul>

<style>
  ul { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 2px 20px; margin: 0; padding: 0; list-style: none; }
  label { display: flex; align-items: center; gap: 12px; min-height: 48px; padding: 4px 0; cursor: pointer; }
  span { display: grid; min-width: 0; line-height: 1.3; }
  small { color: var(--muted); font-size: 13px; font-variant-numeric: tabular-nums; }
</style>
