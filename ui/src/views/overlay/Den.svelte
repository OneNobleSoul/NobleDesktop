<script lang="ts">
  // Transparent window on the desktop behind all programs, for a companion that lives there.
  import CompanionLayer from './CompanionLayer.svelte';

  const monitor = Number(new URLSearchParams(location.search).get('monitor') ?? 0) || 0;
</script>

<div><CompanionLayer {monitor} behind /></div>

<style>
  div { position: fixed; inset: 0; overflow: hidden; pointer-events: none; }
</style>
