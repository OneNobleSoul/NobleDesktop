<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import ClipboardList from '@lucide/svelte/icons/clipboard-list';
  import Pin from '@lucide/svelte/icons/pin';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import { enabled } from '../../state/app.svelte';
  import { translator } from '../../state/i18n.svelte';
  import type { ClipEntry } from '../../types';
  import { flag } from '../config';
  import { isPreview } from '../context';
  import { fileList } from '../data/files';
  import { hostOf } from '../data/links';
  import { useClips } from '../data/sources';
  import ClipImage from '../parts/ClipImage.svelte';
  import FileGlyph from '../parts/FileGlyph.svelte';
  import Head from '../parts/Head.svelte';
  import Hint from '../parts/Hint.svelte';
  import ModuleGate from '../parts/ModuleGate.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const t = translator({
    off: ['Der Verlauf der Zwischenablage ist ausgeschaltet.', 'The clipboard history is switched off.'],
    title: ['Zwischenablage', 'Clipboard'],
    empty: ['Kopier etwas, dann steht es hier.', 'Copy something and it shows up here.'],
    noPins: ['Noch nichts angeheftet.', 'Nothing pinned yet.'],
    failed: ['Der Verlauf konnte nicht geladen werden.', 'The history could not be loaded.'],
    retry: ['Noch einmal', 'Try again'],
    copy: ['Kopieren: {text}', 'Copy: {text}'],
    copied: ['Kopiert', 'Copied'],
    image: ['Bild, {w} × {h}', 'Picture, {w} × {h}'],
    more: ['{name} und {n} weitere', '{name} and {n} more'],
    pinned: ['Angeheftet', 'Pinned'],
  });
  const live = useClips(() => enabled('clipboard'));
  const preview = isPreview();
  const entries = $derived(flag(widget, 'pinned') ? live.value.filter((c) => c.pinned) : live.value);

  function describe(c: ClipEntry): string {
    if (c.kind === 'image') return t('image', { w: c.width, h: c.height });
    if (c.kind !== 'files') return c.text;
    const [name = '', ...rest] = fileList(c.text);
    return rest.length ? t('more', { name, n: rest.length }) : name;
  }
  let copied = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;
  async function copy(id: string): Promise<void> {
    await attempt(async () => {
      await call('clip_copy', { id });
      copied = id;
      clearTimeout(timer);
      timer = setTimeout(() => (copied = ''), 1400);
    });
  }
  $effect(() => () => clearTimeout(timer));
</script>

<ModuleGate module="clipboard" icon={ClipboardList} off={t('off')}>
  <div class="clipboard">
    <Head title={t('title')} />
    {#if live.status === 'error'}
      <Hint icon={ClipboardList} text={t('failed')} action={{ label: t('retry'), run: live.reload }} />
    {:else if entries.length}
      <ul>
        {#each entries as c (c.id)}
          <li>
            <button type="button" class={[c.kind, { copied: copied === c.id }]} aria-label={t('copy', { text: describe(c).slice(0, 80) })} onclick={() => copy(c.id)}>
              {#if c.kind === 'color'}<i class="swatch" style:background={c.text}></i>{/if}
              {#if c.kind === 'files'}<i class="glyph"><FileGlyph name={fileList(c.text)[0] ?? ''} /></i>{/if}
              {#if c.kind === 'image' && !preview}<ClipImage id={c.id} />{/if}
              <span class="text">
                {#if c.kind === 'link'}<b>{hostOf(c.text)}</b><small>{c.text.replace(/^https?:\/\/(?:www\.)?[^/]+/, '')}</small>{:else}{describe(c)}{/if}
              </span>
              {#if c.pinned && copied !== c.id}<Pin aria-label={t('pinned')} />{/if}
              {#if copied === c.id}<span class="done" role="status"><Check aria-hidden="true" />{t('copied')}</span>{/if}
            </button>
          </li>
        {/each}
      </ul>
    {:else if live.status === 'ready'}
      <Hint icon={ClipboardList} text={t(flag(widget, 'pinned') ? 'noPins' : 'empty')} />
    {/if}
  </div>
</ModuleGate>

<style>
  .clipboard { position: absolute; inset: 0; display: flex; flex-direction: column; gap: 8px; padding: var(--pad) var(--pad) 0; }
  ul { flex: 1; min-height: 0; margin: 0 -10px; padding: 0 0 16px; list-style: none; display: grid; grid-template-columns: minmax(0, 1fr); gap: 1px; align-content: start; overflow-y: auto; mask: linear-gradient(#000 calc(100% - 14px), transparent); }
  button { position: relative; display: flex; align-items: center; gap: 10px; width: 100%; min-height: 36px; padding: 7px 10px; border: 0; border-radius: 10px; background: none; text-align: left; line-height: 1.35; }
  button:hover { background: var(--hover); }
  button:active { background: var(--press); }
  .text { flex: 1; min-width: 0; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow-wrap: anywhere; }
  .code .text { font: 12.5px/1.45 'JetBrains Mono Variable', monospace; white-space: pre-wrap; }
  .color .text { font-variant-numeric: tabular-nums; font-weight: 600; }
  .link .text { display: flex; gap: 0; white-space: nowrap; }
  .link b { font-weight: 600; }
  .link small { min-width: 0; overflow: hidden; text-overflow: ellipsis; font-size: inherit; color: var(--muted); }
  .swatch { flex: none; width: 26px; height: 26px; border-radius: 8px; box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.2); }
  .glyph { flex: none; width: 26px; height: 26px; }
  button > :global(svg) { flex: none; width: 14px; height: 14px; color: var(--accent); }
  .copied .text { opacity: 0.35; }
  .done { position: absolute; right: 10px; top: 50%; translate: 0 -50%; display: flex; align-items: center; gap: 5px; font-weight: 650; color: var(--accent); }
  .done :global(svg) { width: 16px; height: 16px; stroke-width: 3; }
</style>
