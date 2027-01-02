<script lang="ts">
  // One widget with its surface. Used on the desk and, scaled down, in the previews of the hub.
  // Without `interactive` it is a picture: sample content, no subscriptions, no mouse or keyboard.
  import type { Component } from 'svelte';
  import Glass from '../glass/Glass.svelte';
  import { translator } from '../state/i18n.svelte';
  import type { Material, WidgetInstance } from '../types';
  import { flag } from './config';
  import { setPreview } from './context';
  import { guestId, guests } from './guests.svelte';
  import { widgetDef, type WidgetProps } from './registry';
  import { saveWidgetConfig } from './save.svelte';

  interface Props {
    widget: WidgetInstance;
    interactive?: boolean;
    /** Default: material and radius of the current look. */
    material?: Material;
    radius?: number;
    /** How large the content is drawn, while the widget keeps its size. */
    zoom?: number;
    /** What the glass shows behind it. Default: the wallpaper, and nothing in a picture. */
    backdrop?: 'scene' | 'none';
    onconfig?: (config: Record<string, unknown>) => void;
  }
  let { widget, interactive = false, material, radius, zoom = 1, backdrop = interactive ? 'scene' : 'none', onconfig }: Props = $props();

  const t = translator({
    unknown: ['Dieses Widget kennt deine Version noch nicht.', 'Your version does not know this widget yet.'],
    missing: ['„{id}“ ist hier nicht installiert.', '“{id}” is not installed here.'],
    broken: ['Dieses Widget ist gestolpert.', 'This widget tripped.'],
    retry: ['Neu laden', 'Reload'],
  });

  // svelte-ignore state_referenced_locally
  if (!interactive) setPreview();

  const def = $derived(widgetDef(widget.kind));
  const guest = $derived(guestId(widget.kind));
  const bare = $derived(def?.floats?.(widget) || (def?.config.some((f) => f.key === 'surface') === true && !flag(widget, 'surface')));
  const save = (config: Record<string, unknown>) => (onconfig ? onconfig(config) : interactive && saveWidgetConfig(widget.id, config));

  let View = $state.raw<Component<WidgetProps>>();
  let failed = $state(false);
  $effect(() => {
    const load = def?.load;
    let current = true;
    failed = false;
    load?.().then((m) => current && (View = m.default), () => current && (failed = true));
    return () => (current = false);
  });
</script>

{#snippet message(text: string, retry?: () => void)}
  <div class="message">
    <p>{text}</p>
    {#if retry}<button type="button" onclick={retry}>{t('retry')}</button>{/if}
  </div>
{/snippet}

{#snippet content()}
  <div class={['content', { bare }]} style:zoom={zoom === 1 ? undefined : zoom}>
    {#if !def}
      <!-- An own widget is missing only when the list of them is there. -->
      {#if guest === undefined}{@render message(t('unknown'))}{:else if guests.known}{@render message(t('missing', { id: guest }))}{/if}
    {:else if failed}
      {@render message(t('broken'))}
    {:else if View}
      <svelte:boundary onerror={(e) => console.error(widget.kind, e)}>
        <View {widget} onconfig={save} />
        {#snippet failed(_error, reset)}{@render message(t('broken'), reset)}{/snippet}
      </svelte:boundary>
    {/if}
  </div>
{/snippet}

<div class="widget" style:width="{widget.w}px" style:height="{widget.h}px" inert={!interactive}>
  {#if bare}
    {@render content()}
  {:else}
    <Glass {material} {radius} {backdrop}>{@render content()}</Glass>
  {/if}
</div>

<style>
  .widget { position: relative; font-size: 14px; line-height: 1.4; color: var(--text); }
  .widget > :global(.glass) { width: 100%; height: 100%; }
  .content {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    container-type: size;
    /* Padding of the widgets. Follows the radius, so text never sits in a rounded corner. */
    --pad: clamp(13px, max(8cqmin, var(--radius) * 0.8), 26px);
    --quiet: rgb(var(--text-rgb) / 0.1);
  }
  .bare { text-shadow: 0 1px 3px rgb(var(--bg-rgb) / 0.55), 0 0 24px rgb(var(--bg-rgb) / 0.45); }
  .message { display: grid; place-content: center; justify-items: center; gap: 10px; height: 100%; padding: 16px; text-align: center; color: var(--muted); }
  .message button { border: 0; border-radius: 8px; padding: 5px 12px; background: var(--quiet); color: var(--text); font-weight: 600; }
</style>
