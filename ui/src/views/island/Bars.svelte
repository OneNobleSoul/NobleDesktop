<script lang="ts">
  // Shows that music plays. The browser moves the bars without any script.
  let { still = false }: { still?: boolean } = $props();
</script>

<span class={['bars', { still }]} aria-hidden="true"><i></i><i></i><i></i><i></i></span>

<style>
  .bars { flex: none; display: flex; align-items: center; gap: 2.5px; height: 14px; }
  i { width: 2.5px; height: 100%; border-radius: 2px; background: var(--accent); transform: scaleY(0.35); animation: sway 1.1s ease-in-out infinite alternate; }
  i:nth-child(1) { animation-duration: 0.9s; }
  i:nth-child(2) { animation-delay: -0.55s; }
  i:nth-child(3) { animation-duration: 0.75s; animation-delay: -0.3s; }
  i:nth-child(4) { animation-duration: 1.3s; animation-delay: -0.8s; }
  .still i { animation-play-state: paused; }
  @keyframes sway { from { transform: scaleY(0.25); } 55% { transform: scaleY(0.7); } to { transform: scaleY(1); } }
  @media (prefers-reduced-motion: reduce) { i { animation: none; } i:nth-child(even) { transform: scaleY(0.8); } }
</style>
