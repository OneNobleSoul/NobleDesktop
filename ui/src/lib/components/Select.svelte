<script lang="ts" generics="T extends string">
  interface Props {
    value: T;
    options: { value: T; label: string }[];
    label: string;
    onchange: (value: T) => void;
  }
  let { value, options, label, onchange }: Props = $props();
</script>

<select {value} aria-label={label} onchange={(e) => onchange(e.currentTarget.value as T)}>
  {#each options as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
</select>

<style>
  select {
    height: 34px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--hover);
    max-width: 260px;
  }
  option { background: var(--surface); color: var(--text); }
</style>
