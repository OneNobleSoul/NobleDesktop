<script lang="ts">
  // A widget of the desk without its surface. It brings its data, its empty states and its errors along.
  import type { WidgetInstance } from '$lib/types';
  import { widgetDef, type WidgetKind } from '$lib/widgets/registry';

  interface Props { kind: WidgetKind; config?: Record<string, unknown> }
  let { kind, config = {} }: Props = $props();

  let chosen = $state<Record<string, unknown>>({});
  const widget = $derived<WidgetInstance>({ id: `island-${kind}`, kind, monitor: 0, x: 0, y: 0, w: 0, h: 0, config: { ...config, ...chosen } });
  const view = $derived(widgetDef(kind)?.load());
</script>

<div class={['kind', { roomy: kind === 'focus' }]}>
  {#await view then module}
    {#if module}<module.default {widget} onconfig={(change) => (chosen = { ...chosen, ...change })} />{/if}
  {/await}
</div>

<style>
  .kind { position: relative; width: 100%; height: 100%; container-type: size; --pad: 20px; --quiet: rgb(var(--text-rgb) / 0.1); }
  .roomy { --pad: 40px; }
</style>
