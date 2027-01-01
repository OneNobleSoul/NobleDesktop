<script lang="ts">
  // Slider with its value next to it.
  import Slider from '$lib/components/Slider.svelte';

  interface Props {
    label: string;
    value: number;
    min: number;
    max: number;
    step?: number;
    disabled?: boolean;
    format?: (value: number) => string;
    oninput: (value: number) => void;
  }
  let { label, value, min, max, step = 1, disabled = false, format = String, oninput }: Props = $props();
</script>

<Slider {label} {value} {min} {max} {step} {disabled} {oninput} />
<output>{format(value)}</output>

<style>
  output { min-width: 52px; text-align: right; font-variant-numeric: tabular-nums; font-weight: 600; white-space: nowrap; }
</style>
