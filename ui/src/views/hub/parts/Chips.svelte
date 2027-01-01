<script lang="ts">
  // Editable list of short texts: keywords, programs, domains.
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { translator } from '$lib/state/i18n.svelte';

  interface Props {
    values: string[];
    label: string;
    placeholder: string;
    empty: string;
    /** Returns the text to store, or an error to show. */
    parse?: (input: string) => { value: string } | { error: string };
    onchange: (values: string[]) => void;
  }
  let { values, label, placeholder, empty, parse = (input) => ({ value: input.trim() }), onchange }: Props = $props();

  const t = translator({
    add: ['Hinzufügen', 'Add'],
    remove: ['{name} entfernen', 'Remove {name}'],
    known: ['Steht schon in der Liste.', 'Already in the list.'],
  });
  let draft = $state('');
  let error = $state('');

  function add(e: SubmitEvent): void {
    e.preventDefault();
    if (!draft.trim()) return;
    const next = [...values];
    // Several entries can be pasted at once.
    for (const part of draft.split(/[\n,;]+/).filter((x) => x.trim())) {
      const result = parse(part);
      if ('error' in result) return void (error = result.error);
      if (!next.some((v) => v.toLowerCase() === result.value.toLowerCase())) next.push(result.value);
    }
    if (next.length === values.length) return void (error = t('known'));
    draft = error = '';
    onchange(next);
  }
</script>

<form onsubmit={add}>
  <TextField bind:value={draft} {label} {placeholder} {error} oninput={() => (error = '')} />
  <Button type="submit" disabled={!draft.trim()}><Plus />{t('add')}</Button>
</form>
{#if values.length}
  <ul aria-label={label}>
    {#each values as value (value)}
      <li>
        <span class="selectable">{value}</span>
        <button type="button" aria-label={t('remove', { name: value })} onclick={() => onchange(values.filter((v) => v !== value))}><X /></button>
      </li>
    {/each}
  </ul>
{:else}
  <p>{empty}</p>
{/if}

<style>
  form { display: flex; align-items: flex-start; gap: 8px; }
  form :global(.field) { flex: 1; max-width: 420px; }
  ul { display: flex; flex-wrap: wrap; gap: 6px; margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; height: 32px; padding-left: 12px; border-radius: 16px; background: var(--hover); font-weight: 550; }
  li button { display: grid; place-items: center; width: 30px; height: 32px; padding: 0; border: 0; border-radius: 16px; background: transparent; color: var(--muted); }
  li button:hover { color: var(--bad); }
  li button :global(svg) { width: 14px; height: 14px; }
  p { color: var(--muted); }
</style>
