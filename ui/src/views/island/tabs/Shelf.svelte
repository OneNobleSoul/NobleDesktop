<script lang="ts">
  // The shelf as on the desk. Only the empty state differs: a drag never opens the island, so
  // nothing can be dropped here.
  import Inbox from '@lucide/svelte/icons/inbox';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { useShelf } from '$lib/widgets/data/sources';
  import Hint from '$lib/widgets/parts/Hint.svelte';
  import Kind from '../Kind.svelte';

  const t = translator({
    empty: ['Hier liegen die Dateien, die du auf der Ablage sammelst.', 'The files you collect on the shelf are kept here.'],
    open: ['Ablage öffnen', 'Open the shelf'],
  });
  const live = useShelf();
</script>

{#if live.status === 'ready' && !live.value.length}
  <Hint icon={Inbox} text={t('empty')} action={{ label: t('open'), run: () => void attempt(() => call('flyout_toggle', { id: 'shelf' })) }} />
{:else}
  <Kind kind="shelf" />
{/if}
