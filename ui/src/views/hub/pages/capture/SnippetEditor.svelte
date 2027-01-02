<script lang="ts">
  import { untrack } from 'svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import Check from '@lucide/svelte/icons/check';
  import Button from '$lib/components/Button.svelte';
  import Modal from '$lib/components/Modal.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { candidates, MAX_FIELDS } from '$lib/snippets/fill';
  import { MAX_KEYWORDS, MAX_TEXT, MAX_TITLE, snippets, type TextSnippet } from '$lib/snippets/store';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';
  import Confirm from '../../parts/Confirm.svelte';
  import { Job } from '../workspaces/job.svelte';

  interface Props {
    /** Missing for a new one. */
    snippet?: TextSnippet | undefined;
    onclose: () => void;
  }
  let { snippet, onclose }: Props = $props();

  const t = translator({
    fresh: ['Neuer Baustein', 'New snippet'], edit: ['Baustein bearbeiten', 'Edit snippet'],
    title: ['Titel', 'Title'], example: ['Zum Beispiel Portscan', 'For example Portscan'],
    text: ['Text', 'Text'], long: ['Höchstens {max} Zeichen gehen.', 'There can be at most {max} characters.'],
    replace: ['Beim Einfügen ersetzen', 'Replace when inserting'],
    replaceHint: ['Tippe auf einen Namen, wenn er so stehen bleiben soll.', 'Tap a name if it should stay as it is.'],
    full: ['Mehr als {max} Platzhalter gehen nicht.', 'There can be at most {max} placeholders.'],
    help: ['{ziel} wird gefragt. {datum}, {uhrzeit} und {zwischenablage} füllen sich selbst.', '{target} is asked for. {date}, {time} and {clipboard} fill themselves.'],
    keywords: ['Stichwörter', 'Keywords'], keywordsHint: ['Damit findest du ihn auch.', 'You can find it with these, too.'],
    cancel: ['Abbrechen', 'Cancel'], save: ['Speichern', 'Save'],
    discard: ['Änderungen verwerfen?', 'Discard the changes?'], discardText: ['Was du hier geändert hast, ist noch nicht gespeichert.', 'What you have changed here is not saved yet.'], discardDo: ['Verwerfen', 'Discard'],
  });

  const stored = untrack(() => snippet);
  let title = $state(stored?.title ?? '');
  let text = $state(stored?.text ?? '');
  let keywords = $state(stored?.keywords ?? '');
  /** What was decided about a name. It stays while the text changes. */
  const decided = new SvelteMap((stored ? candidates(stored.text) : []).map(({ name }) => [name, stored!.fields.includes(name)]));

  const names = $derived(candidates(text).map(({ name, likely }) => ({ name, on: decided.get(name) ?? likely })));
  const fields = $derived(names.filter((n) => n.on).map((n) => n.name));
  const isFull = $derived(fields.length > MAX_FIELDS);
  const isLong = $derived(text.length > MAX_TEXT && Array.from(text).length > MAX_TEXT);
  const current = $derived(JSON.stringify([title, text, keywords, fields]));
  const before = untrack(() => current);

  const job = new Job();
  let leaving = $state(false);
  const save = () => job.run(() => snippets.save({ ...(stored && { id: stored.id }), title: title.trim(), text, keywords: keywords.trim(), fields }), onclose);
  const close = () => (current === before ? onclose() : (leaving = true));
</script>

<Modal title={t(stored ? 'edit' : 'fresh')} wide onclose={close}>
  <form id="snippet" onsubmit={(e) => { e.preventDefault(); void save(); }}>
    <div class="field">
      <span>{t('title')}</span>
      <!-- svelte-ignore a11y_autofocus -->
      <TextField bind:value={title} label={t('title')} placeholder={t('example')} maxlength={MAX_TITLE} autofocus />
    </div>
    <div class="field">
      <label for="snippet-text">{t('text')}</label>
      <textarea id="snippet-text" bind:value={text} rows="8" spellcheck="false" autocomplete="off" aria-describedby="snippet-help"></textarea>
      {#if isLong}<small class="problem" role="alert">{t('long', { max: formatNumber(MAX_TEXT) })}</small>{/if}
      <small id="snippet-help">{t('help')}</small>
    </div>
    {#if names.length}
      <div class="field" role="group" aria-labelledby="snippet-names">
        <span id="snippet-names">{t('replace')}</span>
        <div class="names">
          {#each names as { name, on } (name)}
            <button type="button" aria-pressed={on} onclick={() => decided.set(name, !on)}>{#if on}<Check />{/if}<span>{`{${name}}`}</span></button>
          {/each}
        </div>
        {#if isFull}<small class="problem" role="alert">{t('full', { max: MAX_FIELDS })}</small>{:else}<small>{t('replaceHint')}</small>{/if}
      </div>
    {/if}
    <div class="field">
      <span>{t('keywords')}</span>
      <TextField bind:value={keywords} label={t('keywords')} maxlength={MAX_KEYWORDS} />
      <small>{t('keywordsHint')}</small>
    </div>
  </form>
  {#snippet actions()}
    {#if job.problem}<p class="problem" role="alert">{job.problem}</p>{/if}
    <Button variant="ghost" onclick={close}>{t('cancel')}</Button>
    <Button type="submit" form="snippet" variant="primary" disabled={job.isBusy || !title.trim() || !text || isLong || isFull}>{t('save')}</Button>
  {/snippet}
</Modal>
{#if leaving}<Confirm title={t('discard')} text={t('discardText')} confirm={t('discardDo')} danger onconfirm={onclose} onclose={() => (leaving = false)} />{/if}

<style>
  form { display: grid; grid-template-columns: minmax(0, 1fr); gap: 16px; }
  .field { display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; }
  .field > span, label { font-weight: 600; }
  textarea { min-height: 120px; max-height: 46vh; padding: 10px 12px; border: 1px solid var(--line); border-radius: 10px; background: rgb(var(--bg-rgb) / 0.35); font: 500 13.5px/1.55 'JetBrains Mono Variable', 'Cascadia Code', monospace; font-variant-ligatures: none; tab-size: 4; resize: vertical; }
  textarea:focus { outline: none; border-color: var(--accent); }
  small { color: var(--muted); font-size: 13px; }
  .names { display: flex; flex-wrap: wrap; gap: 6px; }
  .names button { display: inline-flex; align-items: center; gap: 6px; max-width: 100%; min-height: 30px; padding: 4px 12px; border: 1px solid var(--line); border-radius: 15px; background: transparent; color: var(--muted); font: 500 13px/1.4 'JetBrains Mono Variable', 'Cascadia Code', monospace; font-variant-ligatures: none; }
  .names button:hover { background: var(--hover); color: var(--text); }
  .names [aria-pressed='true'] { border-color: transparent; background: rgb(var(--accent-rgb) / 0.2); color: var(--text); }
  .names [aria-pressed='true']:hover { background: rgb(var(--accent-rgb) / 0.3); }
  .names span { overflow-wrap: anywhere; }
  .names :global(svg) { flex: none; width: 14px; height: 14px; color: var(--accent); }
  .problem { color: color-mix(in srgb, #e2485c 70%, var(--text)); font-size: 13px; overflow-wrap: anywhere; }
  p.problem { flex: 1; align-self: center; }
</style>
