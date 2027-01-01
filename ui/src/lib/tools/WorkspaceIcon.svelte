<script lang="ts">
  // Picture of a workspace: a window with panes, the largest one holds its first letter.
  import { initial } from './appGlyph';

  interface Props { name: string; size: number }
  let { name, size }: Props = $props();
</script>

<span class="workspace" style:--s="{size}px" aria-hidden="true"><b>{initial(name)}</b><i></i><i></i></span>

<style>
  .workspace {
    display: grid; grid-template: 1fr 1fr / 1.9fr 1fr; gap: calc(var(--s) * 0.055); flex: none; width: var(--s); height: var(--s); padding: calc(var(--s) * 0.1);
    border-radius: calc(var(--s) * 0.26); background: color-mix(in oklab, var(--accent) 30%, var(--surface)); box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.12);
  }
  b, i { border-radius: calc(var(--s) * 0.09); }
  b { grid-row: 1 / 3; display: grid; place-items: center; border-top-left-radius: calc(var(--s) * 0.17); border-bottom-left-radius: calc(var(--s) * 0.17); background: var(--accent); color: var(--on-accent); font: 750 calc(var(--s) * 0.42) / 1 var(--font-display); }
  i { background: color-mix(in oklab, var(--accent) 55%, var(--surface)); }
  i:first-of-type { border-top-right-radius: calc(var(--s) * 0.17); }
  i:last-of-type { border-bottom-right-radius: calc(var(--s) * 0.17); }
</style>
