<script lang="ts">
  // What has to be known before a snippet is inserted: the values of its placeholders, and whether a terminal
  // may run it at once.
  import ArrowLeft from '@lucide/svelte/icons/arrow-left';
  import Check from '@lucide/svelte/icons/check';
  import { tick, untrack } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import { takeFocus } from '$lib/components/focus.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { parts } from '$lib/snippets/fill';
  import type { Filling, Inserter } from './insert.svelte';
  import { forget, hasValues } from './values';

  let { inserter, filling }: { inserter: Inserter; filling: Filling } = $props();
  const t = translator({
    back: ['Zurück', 'Back'],
    preview: ['Vorschau', 'Preview'],
    insert: ['Einfügen', 'Insert'],
    copy: ['Kopieren', 'Copy'],
    copied: ['Kopiert', 'Copied'],
    forget: ['Werte vergessen', 'Forget values'],
    empty: ['Noch ausfüllen', 'Still empty'],
    noClip: ['In der Zwischenablage ist kein Text.', 'There is no text in the clipboard.'],
    lines: ['Das sind {n} Zeilen. {app} führt sie vielleicht sofort aus.', 'These are {n} lines. {app} may run them at once.'],
    control: ['Der Text enthält Steuerzeichen. {app} führt sie vielleicht sofort aus.', 'The text contains control characters. {app} may run them at once.'],
    always: ['Trotzdem einfügen', 'Insert anyway'],
    copyOnly: ['Nur kopieren', 'Copy only'],
  });
  const DOTS = '••••••••';
  /** Enough to read, and still fast while typing. */
  const MAX_SHOWN = 4000;

  const question = $derived(inserter.question);
  const values = $derived({ ...inserter.values, ...filling.known });
  const shown = $derived(parts(filling.snippet.text, filling.snippet.fields, values));
  let missing = $state<string | null>(null);
  let canForget = $state(hasValues());
  let form = $state<HTMLElement>();

  const shorten = (text: string) => (text.length > MAX_SHOWN ? `${text.slice(0, MAX_SHOWN)}…` : text);
  const inputs = () => [...(form?.querySelectorAll('input') ?? [])];
  function focus(at: number): void {
    const input = inputs()[at];
    input?.focus();
    input?.select();
  }
  // Also after the way back from the question.
  $effect(() => {
    if (!question) untrack(() => focus(0));
  });

  function submit(how: 'ask' | 'copy'): void {
    missing = inserter.submit(how) ?? null;
    if (missing !== null) focus(filling.fields.findIndex((f) => f.name === missing));
  }
  async function clear(): Promise<void> {
    forget();
    canForget = false;
    for (const { name } of filling.fields) inserter.values[name] = '';
    await tick();
    focus(0);
  }

  function keys(e: KeyboardEvent): void {
    if (e.isComposing) return;
    const at = inputs().indexOf(e.target as HTMLInputElement);
    // The web view would print or save the page.
    const browser = e.ctrlKey && /^[ps]$/i.test(e.key);
    if (e.key === 'Escape') inserter.back();
    // The one that has opened this view or the question may still be down, and must not choose anything here.
    else if (!browser && (e.key !== 'Enter' || (at < 0 && !e.repeat))) return;
    else if (!browser && !e.repeat) {
      if (!e.ctrlKey && at < filling.fields.length - 1) focus(at + 1);
      else submit(filling.how);
    }
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section onkeydown={keys} aria-label={filling.snippet.title}>
  <header>
    <IconButton label={t('back')} onclick={() => inserter.back()}><ArrowLeft /></IconButton>
    <h2>{filling.snippet.title}</h2>
  </header>

  <div class="body" bind:this={form}>
    {#if filling.fields.length && !question}
      <div class="fields">
        {#each filling.fields as field, i (field.name)}
          <label for="field-{i}">{field.name}</label>
          <div>
            <input
              id="field-{i}"
              type={field.secret ? 'password' : 'text'}
              bind:value={inserter.values[field.name]}
              oninput={() => missing === field.name && (missing = null)}
              aria-invalid={missing === field.name ? 'true' : undefined}
              autocomplete={field.secret ? 'new-password' : 'off'}
              spellcheck="false"
            />
            {#if missing === field.name}<small role="alert">{t('empty')}</small>
            {:else if field.noClip}<small>{t('noClip')}</small>{/if}
          </div>
        {/each}
      </div>
    {/if}
    <pre class="selectable" aria-label={t('preview')}>{#each shown as part, i (i)}{#if 'text' in part}{shorten(part.text)}{:else if !part.value}<i>{part.raw}</i>{:else}<mark>{filling.hidden.includes(part.name) ? DOTS : shorten(part.value)}</mark>{/if}{/each}</pre>
  </div>

  {#if inserter.copied !== null}
    <footer><span class="done" role="status"><Check />{t('copied')}</span></footer>
  {:else if question}
    <div class="question" role="alertdialog" aria-labelledby="question">
      <p id="question">{question.lines ? t('lines', { n: question.lines, app: question.app }) : t('control', { app: question.app })}</p>
      <div>
        <Button size="sm" variant="ghost" onclick={() => inserter.answer('always')}>{t('always')}</Button>
        <Button size="sm" variant="primary" onclick={() => inserter.answer('copy')} {@attach takeFocus}>{t('copyOnly')}</Button>
      </div>
    </div>
  {:else}
    <footer>
      {#if canForget}<Button size="sm" variant="ghost" onclick={() => void clear()}>{t('forget')}</Button>{/if}
      <span></span>
      <Button size="sm" variant={filling.how === 'copy' ? 'primary' : 'ghost'} onclick={() => submit('copy')}>{t('copy')}</Button>
      <Button size="sm" variant={filling.how === 'copy' ? 'ghost' : 'primary'} onclick={() => submit('ask')}>{t('insert')}</Button>
    </footer>
  {/if}
</section>

<style>
  section { display: flex; flex-direction: column; flex: 1; min-height: 0; }
  header { display: flex; align-items: center; gap: 10px; flex: none; padding: 14px 14px 10px; }
  h2 { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font: 650 19px/1.3 var(--font-display); }
  .body { flex: 1; min-height: 0; max-height: 480px; padding: 2px 20px 14px; overflow-y: auto; }
  .fields { display: grid; grid-template-columns: fit-content(38%) minmax(0, 1fr); gap: 8px 14px; margin-bottom: 14px; }
  label { padding-top: 8px; font-weight: 600; line-height: 20px; overflow-wrap: anywhere; }
  input { width: 100%; height: 36px; padding: 0 12px; border: 1px solid var(--line); border-radius: min(var(--radius), 10px); background: var(--hover); font: 500 14px/1 'JetBrains Mono Variable', 'Cascadia Code', monospace; font-variant-ligatures: none; }
  input:focus { outline: none; border-color: var(--accent); }
  input[aria-invalid] { border-color: #e2485c; }
  small { display: block; margin-top: 3px; color: var(--muted); font-size: 12.5px; }
  small[role='alert'] { color: color-mix(in srgb, #e2485c 70%, var(--text)); }
  pre { margin: 0; padding: 11px 14px; border-radius: min(var(--radius), 12px); background: var(--hover); font: 500 13px/1.55 'JetBrains Mono Variable', 'Cascadia Code', monospace; font-variant-ligatures: none; white-space: pre-wrap; overflow-wrap: anywhere; tab-size: 4; }
  mark { border-radius: 4px; background: rgb(var(--accent-rgb) / 0.26); color: inherit; }
  i { font-style: normal; color: var(--muted); text-decoration: underline dashed; text-underline-offset: 3px; }
  footer, .question { margin-top: auto; }
  footer { display: flex; align-items: center; gap: 6px; flex: none; height: 48px; padding: 0 12px; border-top: 1px solid var(--line); }
  footer > span:empty { flex: 1; }
  .question { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 10px 14px; flex: none; padding: 12px 12px 12px 20px; border-top: 1px solid var(--line); }
  .question p { flex: 1 1 240px; text-wrap: pretty; overflow-wrap: anywhere; }
  .question div { display: flex; gap: 6px; }
  .done { display: flex; align-items: center; gap: 6px; padding: 0 8px; color: var(--accent); font-weight: 650; }
  .done :global(svg) { width: 16px; height: 16px; }
</style>
