<script lang="ts">
  // The closed island above a maximized window: a thin line that takes no clicks.
  interface Props {
    /** From 0 to 1. Without it the line is full. */
    value?: number;
    /** Something new wants attention. */
    alert: boolean;
    still: boolean;
  }
  let { value = 1, alert, still }: Props = $props();
</script>

<div class={['line', { alert, still }]} aria-hidden="true"><i style:width="{Math.max(0, Math.min(1, value)) * 100}%"></i></div>

<style>
  .line { width: 110px; height: 3px; overflow: hidden; border-radius: 0 0 3px 3px; background: rgb(var(--bg-rgb) / 0.55); box-shadow: 0 0 0 0.5px rgb(var(--text-rgb) / 0.25); pointer-events: none; transition: width 0.3s var(--ease); }
  i { display: block; height: 100%; background: var(--accent); transition: width 0.4s linear; }
  .alert { width: 220px; }
  .alert i { background: var(--accent2); animation: blink 0.7s ease-in-out infinite alternate; }
  .still i { animation-play-state: paused; }
  @keyframes blink { to { opacity: 0.35; } }
</style>
