<script lang="ts">
  interface Props { label: string; value: string; type?: 'time' | 'date' | 'datetime-local'; onchange: (value: string) => void }
  let { label, value, type = 'time', onchange }: Props = $props();

  /** A date can be removed. A time is always needed, so an empty field is only a step while typing. */
  function change(next: string): void {
    if (next || type === 'date') onchange(next);
  }
</script>

<input {type} {value} aria-label={label} onchange={(e) => change(e.currentTarget.value)} />

<style>
  input { height: 34px; padding: 0 10px; border: 1px solid var(--line); border-radius: 10px; background: var(--hover); font-variant-numeric: tabular-nums; }
  input::-webkit-calendar-picker-indicator { opacity: 0.6; }
</style>
