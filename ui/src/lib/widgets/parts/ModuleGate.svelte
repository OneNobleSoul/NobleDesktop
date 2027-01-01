<script lang="ts">
  // Widgets of a module that is switched off say so and offer to switch it on.
  import type { Component, Snippet } from 'svelte';
  import { enabled, patch } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import type { ModuleId } from '../../types';
  import { isPreview } from '../context';
  import Hint from './Hint.svelte';

  interface Props { module: ModuleId; icon: Component; off: string; children: Snippet }
  let { module, icon, off, children }: Props = $props();
  const preview = isPreview();
  const t = translator({ on: ['Einschalten', 'Turn on'] });
</script>

{#if preview || enabled(module)}
  {@render children()}
{:else}
  <div><Hint {icon} text={off} action={{ label: t('on'), run: () => patch({ modules: { [module]: true } }) }} /></div>
{/if}

<style>
  div { position: absolute; inset: 0; display: flex; padding: var(--pad); }
</style>
