<script lang="ts">
  interface Props {
    value: number;
    min: number;
    max: number;
    step?: number;
    label: string;
    disabled?: boolean;
    oninput: (value: number) => void;
  }
  let { value, min, max, step = 1, label, disabled = false, oninput }: Props = $props();
  const fill = $derived(((Math.min(max, Math.max(min, value)) - min) / (max - min || 1)) * 100);
</script>

<input type="range" {min} {max} {step} {value} {disabled} aria-label={label} style:--fill="{fill}%" oninput={(e) => oninput(e.currentTarget.valueAsNumber)} />

<style>
  input {
    appearance: none;
    width: 100%;
    min-width: 80px;
    height: 20px;
    margin: 0;
    background: transparent;
  }
  input::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: 3px;
    background: linear-gradient(to right, var(--accent) var(--fill), rgb(var(--text-rgb) / 0.18) var(--fill));
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 16px;
    height: 16px;
    margin-top: -5px;
    border-radius: 8px;
    background: var(--text);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.35);
    transition: transform 0.15s var(--ease);
  }
  input:active::-webkit-slider-thumb { transform: scale(1.2); }
  input:disabled { opacity: 0.45; }
</style>
