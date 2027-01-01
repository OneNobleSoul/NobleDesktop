<script lang="ts">
  interface Props { value: number; label: string; color?: string; height?: number }
  let { value, label, color = 'var(--accent)', height = 8 }: Props = $props();
  const percent = $derived(Math.round(Math.max(0, Math.min(1, value)) * 100));
</script>

<div role="meter" aria-label={label} aria-valuenow={percent} aria-valuemin="0" aria-valuemax="100" style:height="{height}px"><i style:width="{percent}%" style:background={color}></i></div>

<style>
  div { overflow: hidden; border-radius: 99px; background: rgb(var(--text-rgb) / 0.13); }
  i { display: block; height: 100%; min-width: 4px; border-radius: inherit; transition: width 0.4s var(--ease); }
</style>
