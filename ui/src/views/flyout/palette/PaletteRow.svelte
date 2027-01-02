<script lang="ts">
  import { locale, translator } from '$lib/state/i18n.svelte';
  import AppIcon from '$lib/tools/AppIcon.svelte';
  import { keyNames } from '../panel';
  import type { Hit } from './items';
  import Marked from './Marked.svelte';
  import Row from './Row.svelte';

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
    snippet: ['Baustein', 'Snippet'],
  });
  const item = $derived(hit.item);
</script>

<Row {id} {selected} {onselect} {onrun}>
  <span class="icon">
    {#if 'app' in item.icon}<AppIcon name={item.kind === 'window' ? (item.detail ?? item.name) : item.name} target={item.icon.app} size={28} />
    {:else if 'look' in item.icon}<span class="look" style:background={item.icon.look.bg}><i style:background={item.icon.look.accent}></i><i style:background={item.icon.look.accent2}></i></span>
    {:else}<item.icon.glyph />{/if}
  </span>
  <span class="name"><Marked text={item.name} ranges={hit.ranges} />{#if item.detail}<small>{item.detail}</small>{/if}</span>
  <span class="kind">{item.hotkey ? keyNames(item.hotkey, locale.current) : t(item.kind)}</span>
</Row>

<style>
  .icon { display: grid; place-items: center; }
  .icon > :global(svg) { width: 20px; height: 20px; stroke-width: 1.8; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; font-weight: 550; }
  small { margin-left: 10px; font-size: 13px; font-weight: 400; color: var(--muted); }
  .kind { color: var(--muted); font-size: 13px; }
  .look { display: flex; align-items: center; justify-content: center; gap: 3px; width: 28px; height: 28px; border-radius: 8px; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.2); }
  i { width: 8px; height: 8px; border-radius: 4px; }
</style>
