<script lang="ts">
  // One hotkey as a settings row. Has to record a combination like the page of the hotkeys does, pause the
  // hotkeys meanwhile, and refuse what Windows needs, what lacks Ctrl or Alt and what `usedBy` names.
  import X from '@lucide/svelte/icons/x';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import Keys from './Keys.svelte';

  interface Props {
    label: string;
    hint?: string;
    /** Such as `Ctrl+Alt+1`, or empty. */
    value: string;
    /** Another program holds the combination. */
    taken?: boolean;
    /** Name of what uses a combination already, or null. */
    usedBy: (keys: string) => string | null;
    onchange: (value: string) => void;
  }
  let { label, hint = '', value, onchange }: Props = $props();

  const t = translator({ unset: ['Nicht belegt', 'Not set'], clear: ['{name}: Kürzel entfernen', '{name}: remove hotkey'] });
</script>

<Field {label} {hint}>
  {#if value}<Keys keys={value} />{:else}{t('unset')}{/if}
  <IconButton label={t('clear', { name: label })} disabled={!value} onclick={() => onchange('')}><X /></IconButton>
</Field>
