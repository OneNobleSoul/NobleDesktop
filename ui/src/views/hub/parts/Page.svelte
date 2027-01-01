<script lang="ts">
  // Frame of a page: heading, optional main switch, content.
  import type { Snippet } from 'svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { ModuleId } from '$lib/types';

  interface Props {
    title: string;
    lead?: string;
    /** Shows a switch for this module next to the heading. */
    module?: ModuleId;
    actions?: Snippet;
    children: Snippet;
  }
  let { title, lead = '', module, actions, children }: Props = $props();
  const t = translator({ on: ['Eingeschaltet', 'Switched on'], off: ['Ausgeschaltet', 'Switched off'] });
  const active = $derived(module ? app.settings.modules[module] : true);
</script>

<div class="page">
  <header>
    <div class="heading">
      <h1 tabindex="-1">{title}</h1>
      {#if lead}<p>{lead}</p>{/if}
    </div>
    {#if actions}<div class="actions">{@render actions()}</div>{/if}
    {#if module}
      <div class="switch">
        <span aria-hidden="true">{t(active ? 'on' : 'off')}</span>
        <Toggle checked={active} label={title} onchange={(on) => patch({ modules: { [module]: on } })} />
      </div>
    {/if}
  </header>
  {@render children()}
</div>

<style>
  .page { display: grid; align-content: start; gap: 30px; min-height: 100%; max-width: 1240px; margin: 0 auto; padding: 34px 40px 48px; }
  .page:has(> :global(.split)) { max-width: 1600px; }
  header { display: flex; align-items: flex-start; gap: 24px; }
  .heading { display: grid; gap: 6px; flex: 1; min-width: 0; }
  h1 { font: 720 34px/1.1 var(--font-display); letter-spacing: -0.015em; outline: none; }
  p { max-width: 64ch; color: var(--muted); font-size: 15px; text-wrap: pretty; }
  .actions, .switch { display: flex; align-items: center; gap: 8px; min-height: 38px; }
  .switch { gap: 12px; font-weight: 600; color: var(--muted); }
  @container sheet (max-width: 800px) { .page { padding: 26px 28px 40px; } }
</style>
