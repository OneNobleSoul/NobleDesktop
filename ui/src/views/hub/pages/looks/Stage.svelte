<script lang="ts">
  // The selected look on stage. The panel itself wears the look: its colours, font and radius.
  import Check from '@lucide/svelte/icons/check';
  import CopyPlus from '@lucide/svelte/icons/copy-plus';
  import Download from '@lucide/svelte/icons/download';
  import Pencil from '@lucide/svelte/icons/pencil';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { app } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { styleString, themeVars } from '$lib/theme';
  import { APPEARANCE_PARTS, type AppearancePart, type Look } from '$lib/types';
  import MiniDesk from '../../mini/MiniDesk.svelte';
  import Pill from '../../parts/Pill.svelte';
  import { applyLook, deleteLook, duplicateLook, exportLook } from './actions';
  import { compose } from './compose';
  import Facts from './Facts.svelte';

  interface Props {
    /** Null shows the current desktop, which is not saved as a look. */
    look: Look | null;
    keep: AppearancePart[];
    onselect: (id: string) => void;
    onsave: () => void;
    onedit: () => void;
  }
  let { look, keep = $bindable(), onselect, onsave, onedit }: Props = $props();

  const t = translator({
    mine: ['Dein Desktop', 'Your desktop'],
    mineText: ['So sieht es gerade aus. Sichere es als Look, damit du jederzeit zurückkannst.', 'This is how it looks right now. Save it as a look so you can always come back.'],
    save: ['Als Look sichern', 'Save as look'],
    apply: ['Anwenden', 'Apply'],
    active: ['Diesen Look trägst du gerade', 'You are wearing this look'],
    keep: ['Von deinem jetzigen Desktop behalten', 'Keep from your current desktop'],
    wallpaper: ['Hintergrund', 'Wallpaper'], palette: ['Farben', 'Colours'], material: ['Material', 'Material'], effects: ['Effekte', 'Effects'],
    companion: ['Begleiter', 'Companion'], cursor: ['Mauszeiger', 'Pointer'], dock: ['Dock', 'Dock'], widgets: ['Widgets', 'Widgets'],
    duplicate: ['Duplizieren', 'Duplicate'],
    export: ['Als Datei exportieren', 'Export as file'],
    edit: ['Umbenennen', 'Rename'],
    remove: ['Löschen', 'Delete'],
    by: ['von {name}', 'by {name}'],
  });

  let busy = $state(false);
  const current = $derived(app.settings.appearance);
  const shown = $derived(look ? compose(current, look.appearance, keep) : current);
  const active = $derived(look !== null && app.settings.activeLook === look.id);

  const toggle = (part: AppearancePart) => (keep = keep.includes(part) ? keep.filter((p) => p !== part) : [...keep, part]);

  async function apply(): Promise<void> {
    if (!look) return;
    busy = true;
    await applyLook(look, keep);
    busy = false;
  }
  async function duplicate(source: Look): Promise<void> {
    const copy = await duplicateLook(source);
    if (copy) onselect(copy.id);
  }
</script>

<section class="stage" style={styleString(themeVars(shown))} aria-label={look ? local(look.name) : t('mine')}>
  <div class="screen"><MiniDesk appearance={shown} live detailed respectModules={!look} /></div>
  <div class="info">
    <div class="title">
      <h1>{look ? local(look.name) : t('mine')}</h1>
      {#if look}
        <div class="tools">
          {#if !look.builtin}<IconButton label={t('edit')} onclick={onedit}><Pencil /></IconButton>{/if}
          <IconButton label={t('duplicate')} onclick={() => void duplicate(look)}><CopyPlus /></IconButton>
          <IconButton label={t('export')} onclick={() => void exportLook(look)}><Download /></IconButton>
          {#if !look.builtin}<IconButton label={t('remove')} onclick={() => void deleteLook(look)}><Trash2 /></IconButton>{/if}
        </div>
      {/if}
    </div>
    <p>{look ? local(look.description) : t('mineText')}{#if look && !look.builtin && look.author}<span> {t('by', { name: look.author })}</span>{/if}</p>
    <Facts appearance={shown} />
    {#if active}
      <span class="active"><Check />{t('active')}</span>
    {:else if look}
      <Button variant="primary" class="go" disabled={busy} onclick={() => void apply()}>{t('apply')}</Button>
      <fieldset>
        <legend>{t('keep')}</legend>
        {#each APPEARANCE_PARTS as part (part)}
          <Pill pressed={keep.includes(part)} onclick={() => toggle(part)}>{t(part)}</Pill>
        {/each}
      </fieldset>
    {:else}
      <Button variant="primary" class="go" onclick={onsave}>{t('save')}</Button>
    {/if}
  </div>
</section>

<style>
  .stage {
    --line: rgb(var(--text-rgb) / 0.12);
    --hover: rgb(var(--text-rgb) / 0.08);
    --press: rgb(var(--text-rgb) / 0.14);
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    height: 100%;
    background: var(--bg);
    color: var(--text);
    font-family: var(--font);
    overflow: hidden auto;
    transition: background 0.35s, color 0.35s;
  }
  .screen { position: relative; }
  .info { display: grid; align-content: start; justify-items: start; gap: 14px; padding: 26px 30px 28px; }
  .title { display: flex; align-items: flex-start; justify-content: space-between; gap: 16px; width: 100%; }
  h1 { font: 740 clamp(28px, 5cqi, 46px) / 1.05 var(--font-display); letter-spacing: -0.02em; text-wrap: balance; overflow-wrap: anywhere; }
  .tools { display: flex; gap: 2px; margin-top: 2px; }
  p { max-width: 56ch; font-size: 16px; color: var(--muted); text-wrap: pretty; }
  fieldset { display: flex; flex-wrap: wrap; gap: 6px; margin: 4px 0 2px; padding: 0; border: 0; }
  legend { float: left; width: 100%; margin-bottom: 8px; padding: 0; font-size: 13px; color: var(--muted); }
  .stage :global(.go) { height: 44px; padding: 0 26px; font-size: 16px; border-radius: min(var(--radius), 14px); }
  .active { display: flex; align-items: center; gap: 8px; height: 44px; font-weight: 600; font-size: 15px; }
  .active :global(svg) { width: 18px; height: 18px; stroke-width: 3; color: var(--accent); }
  @media (max-height: 740px) {
    .info { gap: 10px; padding: 18px 24px 20px; }
    h1 { font-size: 28px; }
    p { font-size: 14.5px; }
  }
</style>
