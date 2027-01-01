<script lang="ts">
  // Stands for an own widget where its code does not run: in galleries, previews and the browser demo. Has
  // to show `guest_preview`, and this card when the file brings no picture.
  import Puzzle from '@lucide/svelte/icons/puzzle';
  import { local } from '$lib/state/i18n.svelte';
  import type { GuestWidget } from '$lib/types';

  interface Props { guest: GuestWidget }
  let { guest }: Props = $props();
</script>

<div>
  <Puzzle />
  <strong>{local(guest.name)}</strong>
</div>

<style>
  div { display: grid; place-content: center; justify-items: center; gap: 8px; height: 100%; padding: 12px; text-align: center; }
  div :global(svg) { width: 28px; height: 28px; stroke-width: 1.5; color: var(--accent); }
  strong { max-width: 100%; overflow: hidden; text-overflow: ellipsis; font-weight: 650; }
</style>
