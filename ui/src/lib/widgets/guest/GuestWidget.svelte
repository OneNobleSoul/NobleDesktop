<script lang="ts">
  // An own widget on the desk: its frame, the mouse, and what is shown when it was halted or cannot run.
  // Outside of the desk and below WebView2 152 it never loads the frame.
  import type { WidgetProps } from '../registry';
  import { guestDef } from '../guests.svelte';
  import GuestCard from './GuestCard.svelte';

  let { widget }: WidgetProps = $props();
  const guest = $derived(guestDef(widget.kind)?.guest);
</script>

{#if guest}<GuestCard {guest} />{/if}
