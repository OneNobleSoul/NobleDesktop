<script lang="ts">
  // Stands for an own widget where its code does not run: in galleries, previews and the browser demo.
  import Puzzle from '@lucide/svelte/icons/puzzle';
  import { local } from '$lib/state/i18n.svelte';
  import type { GuestWidget } from '$lib/types';
  import { guestPicture } from '../guests.svelte';

  interface Props { guest: GuestWidget }
  let { guest }: Props = $props();

  /** Undefined until it is known whether there is one. */
  let picture = $state.raw<string | null>();
  $effect(() => {
    let current = true;
    void guestPicture(guest).then((url) => current && (picture = url));
    return () => (current = false);
  });
</script>

{#if picture}
  <img src={picture} alt="" draggable="false" />
{:else if picture === null}
  <div>
    <Puzzle />
    <strong>{local(guest.name)}</strong>
  </div>
{/if}

<style>
  img { display: block; width: 100%; height: 100%; object-fit: contain; }
  div { display: grid; place-content: center; justify-items: center; gap: 8px; height: 100%; padding: 12px; text-align: center; }
  div :global(svg) { width: 28px; height: 28px; stroke-width: 1.5; color: var(--accent); }
  strong { max-width: 100%; overflow: hidden; text-overflow: ellipsis; font-weight: 650; }
  @container (max-width: 90px) or (max-height: 90px) {
    div { padding: 0; }
    strong { display: none; }
  }
</style>
