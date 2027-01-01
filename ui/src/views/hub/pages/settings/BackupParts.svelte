<script lang="ts">
  // The parts of a backup to choose from, with size. Used by both dialogs.
  import Field from '$lib/components/Field.svelte';
  import { formatBytes, local } from '$lib/state/i18n.svelte';
  import type { BackupPart, BackupPartInfo } from '$lib/types';
  import { backupPartNames } from '../../names';
  import Check from '../../parts/Check.svelte';

  interface Props { parts: BackupPartInfo[]; /** Parts that stay out. */ left: BackupPart[] }
  let { parts, left = $bindable() }: Props = $props();
</script>

{#each parts.filter((p) => p.items) as part (part.id)}
  <Field label={local(backupPartNames[part.id])}>
    <small>{formatBytes(part.bytes)}</small>
    <Check checked={!left.includes(part.id)} label={local(backupPartNames[part.id])} onchange={(on) => (left = on ? left.filter((id) => id !== part.id) : [...left, part.id])} />
  </Field>
{/each}

<style>
  small { color: var(--muted); font-variant-numeric: tabular-nums; }
</style>
