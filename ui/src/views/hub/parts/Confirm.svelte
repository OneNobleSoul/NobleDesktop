<script lang="ts">
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import { translator } from '$lib/state/i18n.svelte';

  interface Props { title: string; text: string; confirm: string; danger?: boolean; onconfirm: () => void; onclose: () => void }
  let { title, text, confirm, danger = false, onconfirm, onclose }: Props = $props();
  const t = translator({ cancel: ['Abbrechen', 'Cancel'] });
</script>

<Modal {title} {onclose}>
  <p>{text}</p>
  {#snippet actions()}
    <Button variant="ghost" onclick={onclose}>{t('cancel')}</Button>
    <Button variant={danger ? 'danger' : 'primary'} onclick={() => { onclose(); onconfirm(); }}>{confirm}</Button>
  {/snippet}
</Modal>

<style>
  p { color: var(--muted); text-wrap: pretty; }
</style>
