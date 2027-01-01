<script lang="ts">
  // The last text from the screen, to correct it and copy it again. It is gone after ten minutes.
  import Check from '@lucide/svelte/icons/check';
  import Copy from '@lucide/svelte/icons/copy';
  import ScanText from '@lucide/svelte/icons/scan-text';
  import Button from '$lib/components/Button.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { formatNumber, locale, translator } from '$lib/state/i18n.svelte';
  import type { ScreenTextResult } from '$lib/types';
  import { keyNames, type PanelProps } from '../panel';
  import { columnWidth, formsOf, MAX_CHARS, type Form } from './forms';

  let { hide }: PanelProps = $props();

  const t = translator({
    title: ['Text vom Bildschirm', 'Text from the screen'],
    field: ['Erkannter Text', 'Recognised text'],
    forms: ['Form', 'Form'], lines: ['Zeilen', 'Lines'], table: ['Tabelle', 'Table'], single: ['Eine Zeile', 'One line'],
    chars: ['{n} Zeichen', '{n} characters'], oneChar: ['1 Zeichen', '1 character'],
    long: ['Mehr als {n} Zeichen lassen sich nicht kopieren.', 'More than {n} characters cannot be copied.'],
    copy: ['Kopieren', 'Copy'], copied: ['Kopiert', 'Copied'], history: ['Verlauf öffnen', 'Open history'],
    secret: ['Sieht nach einem Geheimnis aus und steht nicht im Verlauf.', 'Looks like a secret and is not in the history.'],
    loading: ['Wird geladen', 'Loading'],
    empty: ['Noch kein Text', 'No text yet'],
    press: ['Drücke {keys} und ziehe einen Rahmen um den Text.', 'Press {keys} and drag a frame around the text.'],
    drag: ['Ziehe einen Rahmen um den Text, den du brauchst.', 'Drag a frame around the text you need.'],
    select: ['Jetzt auswählen', 'Select now'],
    failed: ['Der Text lässt sich nicht laden.', 'The text cannot be loaded.'], again: ['Erneut versuchen', 'Try again'],
  });

  let last = $state.raw<ScreenTextResult | null>();
  let failed = $state(false);
  let form = $state<Form>('lines');
  /** What the user has changed stays when another form is looked at. */
  let texts = $state<Partial<Record<Form, string>>>({});
  let copied = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function load(): Promise<void> {
    failed = false;
    try {
      last = await call('screen_text_last');
      if (!last) return;
      texts = formsOf(last);
      form = last.form;
    } catch {
      failed = true;
    }
  }
  void load();
  $effect(() => () => clearTimeout(timer));

  const hotkey = $derived(app.settings.hotkeys.screenText);
  const text = $derived(texts[form] ?? '');
  const count = $derived([...text].length);
  const forms = $derived((['lines', 'table', 'single'] as const).filter((id) => texts[id] !== undefined).map((id) => ({ value: id, label: t(id) })));

  async function copy(): Promise<void> {
    if (!text.trim() || count > MAX_CHARS) return;
    const wanted = text;
    const done = await attempt(async () => (await call('screen_text_copy', { text: wanted }), true));
    if (!done) return;
    copied = true;
    clearTimeout(timer);
    timer = setTimeout(() => (copied = false), 1600);
  }
  function keys(e: KeyboardEvent): void {
    if (e.key !== 'Enter' || !e.ctrlKey || e.repeat) return;
    e.preventDefault();
    void copy();
  }
  function select(): void {
    hide();
    void attempt(() => call('screen_text'));
  }
  const focus = (field: HTMLTextAreaElement) => field.focus({ preventScroll: true });
</script>

{#if failed}
  <div class="state" role="alert"><strong>{t('failed')}</strong><Button onclick={() => void load()}>{t('again')}</Button></div>
{:else if last === undefined}
  <div class="state" aria-busy="true"><p role="status">{t('loading')}</p></div>
{:else if !last}
  <div class="state">
    <ScanText />
    <strong>{t('empty')}</strong>
    <p>{hotkey ? t('press', { keys: keyNames(hotkey, locale.current) }) : t('drag')}</p>
    <Button variant="primary" onclick={select}>{t('select')}</Button>
  </div>
{:else}
  <header>
    <h2>{t('title')}</h2>
    {#if forms.length > 1}<Segmented label={t('forms')} value={form} options={forms} onchange={(next) => (form = next)} />{/if}
  </header>
  <textarea class={{ table: form === 'table' }} aria-label={t('field')} spellcheck="false" wrap={form === 'table' ? 'off' : 'soft'} style:tab-size={form === 'table' ? `${columnWidth(text)}ch` : undefined} value={text} oninput={(e) => (texts[form] = e.currentTarget.value)} onkeydown={keys} {@attach focus}></textarea>
  {#if last.secret}<p class="remark">{t('secret')}</p>{/if}
  <footer>
    <span class={{ long: count > MAX_CHARS }} role={count > MAX_CHARS ? 'alert' : undefined}>
      {count > MAX_CHARS ? t('long', { n: formatNumber(MAX_CHARS) }) : count === 1 ? t('oneChar') : t('chars', { n: formatNumber(count) })}
    </span>
    {#if enabled('clipboard')}<Button variant="ghost" onclick={() => void attempt(() => call('flyout_toggle', { id: 'clipboard' }))}>{t('history')}</Button>{/if}
    <Button variant="primary" disabled={!text.trim() || count > MAX_CHARS} onclick={() => void copy()}>{#if copied}<Check />{t('copied')}{:else}<Copy />{t('copy')}{/if}</Button>
  </footer>
{/if}

<style>
  header, footer { display: flex; align-items: center; gap: 10px; flex: none; }
  header { justify-content: space-between; min-height: 62px; padding: 14px 16px 10px 20px; }
  h2 { overflow: hidden; font: 650 17px/1.25 var(--font-display); text-overflow: ellipsis; white-space: nowrap; }
  textarea {
    flex: 1; min-height: 0; margin: 0 16px; padding: 12px 14px; border: 1px solid var(--line); border-radius: 12px;
    background: rgb(var(--bg-rgb) / 0.35); line-height: 1.5; resize: none;
  }
  textarea:focus { outline: none; border-color: var(--accent); }
  .table { white-space: pre; }
  .remark { flex: none; padding: 10px 20px 0; color: var(--muted); font-size: 13px; }
  footer { padding: 12px 16px 16px 20px; }
  footer span { flex: 1; min-width: 0; color: var(--muted); font-size: 13px; }
  .long { color: color-mix(in srgb, #e2485c 70%, var(--text)); }
  .state { flex: 1; display: grid; place-content: center; justify-items: center; gap: 8px; padding: 24px; text-align: center; }
  .state > :global(svg) { width: 32px; height: 32px; margin-bottom: 4px; stroke-width: 1.5; color: var(--accent); }
  .state > :global(.btn) { margin-top: 10px; }
  strong { font: 650 18px/1.3 var(--font-display); }
  .state p { max-width: 40ch; color: var(--muted); text-wrap: balance; }
</style>
