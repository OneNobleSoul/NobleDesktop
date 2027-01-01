<script lang="ts">
  interface Props { label: string; value: string; onchange: (value: string) => void }
  let { label, value, onchange }: Props = $props();
</script>

<!-- The limit keeps the options of a widget small enough to be saved. -->
<textarea aria-label={label} {value} rows="5" maxlength="4000" oninput={(e) => onchange(e.currentTarget.value)}></textarea>

<style>
  textarea { width: 100%; min-height: 72px; padding: 8px 12px; border: 1px solid var(--line); border-radius: 10px; background: rgb(var(--bg-rgb) / 0.35); color: var(--text); font: inherit; line-height: 1.45; resize: vertical; }
  textarea:focus { outline: none; border-color: var(--accent); }
</style>
