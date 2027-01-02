<script lang="ts">
  import CodeXml from '@lucide/svelte/icons/code-xml';
  import File from '@lucide/svelte/icons/file';
  import Files from '@lucide/svelte/icons/files';
  import Image from '@lucide/svelte/icons/image';
  import Link from '@lucide/svelte/icons/link-2';
  import Pin from '@lucide/svelte/icons/pin';
  import PinOff from '@lucide/svelte/icons/pin-off';
  import Text from '@lucide/svelte/icons/text';
  import TextQuote from '@lucide/svelte/icons/text-quote';
  import Trash from '@lucide/svelte/icons/trash-2';
  import IconButton from '$lib/components/IconButton.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { ClipEntry } from '$lib/types';
  import ClipImage from './ClipImage.svelte';
  import { preview, sourceName } from './clips';

  interface Props {
    entry: ClipEntry;
    index: number;
    selected: boolean;
    age: string;
    onselect: () => void;
    onpaste: () => void;
    onpin: () => void;
    ondelete: () => void;
    /** Missing for what cannot be a text snippet. */
    onkeep?: (() => void) | undefined;
  }
  let { entry, index, selected, age, onselect, onpaste, onpin, ondelete, onkeep }: Props = $props();

  const t = translator({
    pin: ['Anheften', 'Pin'],
    unpin: ['Nicht mehr anheften', 'Unpin'],
    remove: ['Löschen', 'Delete'],
    keep: ['Als Baustein merken', 'Keep as a snippet'],
    image: ['Bild, {w} × {h}', 'Image, {w} × {h}'],
    more: ['und {n} weitere', 'and {n} more'],
    lines: ['{n} Zeilen', '{n} lines'],
  });
  const p = $derived(preview(entry));
  const meta = $derived([sourceName(entry.sourceApp), age, p.kind === 'code' && p.lines > 4 ? t('lines', { n: p.lines }) : ''].filter(Boolean).join(', '));
</script>

<!-- The search field keeps the focus and handles the keys, see ClipboardPanel. Scrolling below a resting pointer selects nothing. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class={['row', { selected }]} id="clip-{index}" role="option" aria-selected={selected} tabindex="-1" onpointermove={(e) => !selected && (e.movementX || e.movementY) && onselect()} onclick={onpaste}>
  <span class="kind" aria-hidden="true">
    {#if p.kind === 'color'}<i style:background={p.value}></i>
    {:else if p.kind === 'link'}<Link />
    {:else if p.kind === 'code'}<CodeXml />
    {:else if p.kind === 'image'}<Image />
    {:else if p.kind === 'files'}{#if p.more}<Files />{:else}<File />{/if}
    {:else}<Text />{/if}
  </span>
  <span class="body">
    {#if p.kind === 'link'}<span class="line"><b>{p.host}</b>{p.rest}</span>
    {:else if p.kind === 'color'}<span class="line mono">{p.value}</span>
    {:else if p.kind === 'image'}<ClipImage id={entry.id} alt={t('image', { w: p.width, h: p.height })} />
    {:else if p.kind === 'files'}<span class="line"><b>{p.first}</b>{#if p.more} {t('more', { n: p.more })}{/if}</span>
    {:else if p.kind === 'code'}<pre>{p.text}</pre>
    {:else}<span class="text">{p.text}</span>{/if}
    <small>{meta}</small>
  </span>
  <span class="side">
    {#if selected}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <span class="tools" onclick={(e) => e.stopPropagation()}>
        {#if onkeep}<IconButton label={t('keep')} size={28} tabindex={-1} onclick={onkeep}><TextQuote /></IconButton>{/if}
        <IconButton label={t(entry.pinned ? 'unpin' : 'pin')} active={entry.pinned} size={28} tabindex={-1} onclick={onpin}>{#if entry.pinned}<PinOff />{:else}<Pin />{/if}</IconButton>
        <IconButton label={t('remove')} size={28} tabindex={-1} onclick={ondelete}><Trash /></IconButton>
      </span>
    {:else if entry.pinned}<Pin />
    {/if}
    {#if index < 9}<kbd>{index + 1}</kbd>{/if}
  </span>
</div>

<style>
  .row {
    display: grid; grid-template-columns: 22px minmax(0, 1fr) auto; gap: 12px; padding: 9px 12px; border-radius: min(var(--radius), 12px);
    content-visibility: auto; contain-intrinsic-size: auto 56px;
  }
  .selected { background: rgb(var(--accent-rgb) / 0.18); }
  .kind { display: grid; place-items: center; height: 21px; color: var(--muted); }
  .kind :global(svg) { width: 17px; height: 17px; }
  .selected .kind { color: var(--accent); }
  i { width: 20px; height: 20px; border-radius: 6px; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.25); }
  .body { display: grid; gap: 2px; min-width: 0; }
  .text { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; overflow-wrap: anywhere; font-size: 14.5px; }
  .line { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14.5px; }
  b { font-weight: 650; }
  .mono, pre { font-family: 'JetBrains Mono Variable', 'Cascadia Code', monospace; font-size: 13px; }
  pre { margin: 1px 0; line-height: 1.5; overflow: hidden; text-overflow: ellipsis; }
  small { color: var(--muted); font-size: 12.5px; }
  .side { display: flex; align-items: start; gap: 6px; height: 21px; color: var(--muted); }
  .side > :global(svg) { width: 14px; height: 21px; color: var(--accent); }
  .tools { display: flex; margin: -3px 0; }
  kbd { min-width: 12px; font: 600 12.5px/21px var(--font); text-align: center; font-variant-numeric: tabular-nums; }
</style>
