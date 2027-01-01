<script lang="ts">
  // The red dot of a laser pointer. A hand is never quite still, so it trembles a little.
  interface Props {
    /** The centre on the screen. */
    x: number;
    y: number;
    /** Height of the animal in px. */
    size: number;
  }
  let { x, y, size }: Props = $props();
</script>

<span class="laser" aria-hidden="true" style:transform="translate({x}px, {y}px)" style:--d="{size * 0.075}px"><span class="glow"></span><span class="dot"></span></span>

<style>
  /* The pointer is reported 30 times a second, the way in between is filled here. */
  .laser { position: absolute; left: 0; top: 0; pointer-events: none; will-change: transform; transition: transform 40ms linear; }
  .laser > * { position: absolute; border-radius: 50%; }
  .dot {
    inset: calc(var(--d) * -0.75);
    background: radial-gradient(closest-side, #fff 10%, #ffb3ae 24%, #ff2f3f 46%, #f0122b 62%, rgb(255 35 56 / 0.35) 78%, transparent);
    animation: tremble 0.7s steps(7) infinite alternate;
  }
  .glow {
    inset: calc(var(--d) * -2);
    background: radial-gradient(closest-side, rgb(255 40 60 / 0.5), rgb(255 30 55 / 0.16) 45%, transparent);
    animation: breathe 1.3s ease-in-out infinite alternate;
  }
  @keyframes tremble {
    0% { transform: translate(0, 0); }
    20% { transform: translate(calc(var(--d) * 0.12), calc(var(--d) * -0.07)); }
    45% { transform: translate(calc(var(--d) * -0.09), calc(var(--d) * 0.1)); }
    70% { transform: translate(calc(var(--d) * 0.05), calc(var(--d) * 0.12)); }
    100% { transform: translate(calc(var(--d) * -0.12), calc(var(--d) * -0.05)); }
  }
  @keyframes breathe { from { opacity: 0.75; } }
  @media (prefers-reduced-motion: reduce) {
    .laser > * { animation: none; }
  }
</style>
