<script lang="ts">
  import { locale, translator } from '$lib/state/i18n.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import { highlight } from '$lib/tools/fuzzy';
  import { keyNames } from '../panel';
  import type { Hit } from './items';

  interface Props { hit: Hit; id: string; selected: boolean; onselect: () => void; onrun: () => void }
  let { hit, id, selected, onselect, onrun }: Props = $props();
  const t = translator({
    window: ['Fenster', 'Window'],
    app: ['App', 'App'],
    look: ['Look', 'Look'],
    page: ['Hub', 'Hub'],
    action: ['Aktion', 'Action'],
    tool: ['Werkzeug', 'Tool'],
    save: ['Merken', 'Save'],
  });
  const item = $derived(hit.item);
</script>

<!-- The search field keeps the focus and handles the keys, see PalettePanel. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class={['row', { selected }]} {id} role="option" aria-selected={selected} tabindex="-1" onpointermove={(e) => !selected && (e.movementX || e.movementY) && onselect()} onclick={onrun}>
  <span class="icon">
    {#if 'app' in item.icon}<AppIcon name={item.kind === 'window' ? (item.detail ?? item.name) : item.name} target={item.icon.app} size={28} />
    {:else if 'look' in item.icon}<span class="look" style:background={item.icon.look.bg}><i style:background={item.icon.look.accent}></i><i style:background={item.icon.look.accent2}></i></span>
    {:else}<item.icon.glyph />{/if}
  </span>
  <span class="name">{#each highlight(item.name, hit.ranges) as part, i (i)}{#if part.hit}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}{#if item.detail}<small>{item.detail}</small>{/if}</span>
  <span class="kind">{item.hotkey ? keyNames(item.hotkey, locale.current) : t(item.kind)}</span>
</div>

<style>
  .row { display: grid; grid-template-columns: 28px minmax(0, 1fr) auto; align-items: center; gap: 14px; height: 44px; padding: 0 14px 0 10px; border-radius: min(var(--radius), 12px); }
  .selected { background: rgb(var(--accent-rgb) / 0.18); }
  .icon { display: grid; place-items: center; }
  .icon > :global(svg) { width: 20px; height: 20px; stroke-width: 1.8; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; font-weight: 550; }
  mark { background: none; color: var(--accent); }
  small { margin-left: 10px; font-size: 13px; font-weight: 400; color: var(--muted); }
  .kind { color: var(--muted); font-size: 13px; }
  .look { display: flex; align-items: center; justify-content: center; gap: 3px; width: 28px; height: 28px; border-radius: 8px; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.2); }
  i { width: 8px; height: 8px; border-radius: 4px; }
</style>
