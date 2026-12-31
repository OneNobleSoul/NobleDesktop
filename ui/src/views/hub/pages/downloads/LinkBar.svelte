<script lang="ts">
  import ClipboardPaste from '@lucide/svelte/icons/clipboard-paste';
  import Link from '@lucide/svelte/icons/link-2';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { toast } from '$lib/components/toast.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import { problemText } from './problems';
  import { downloads, look, reset } from './state.svelte';

  const t = translator({
    label: ['Link zum Video', 'Link to the video'], hint: ['Link hier einfügen', 'Paste a link here'],
    paste: ['Einfügen', 'Paste'], search: ['Video suchen', 'Find video'], clear: ['Link entfernen', 'Remove the link'],
    looking: ['Das Video wird gesucht. Das kann ein paar Sekunden dauern.', 'Looking for the video. This can take a few seconds.'],
    denied: ['Einfügen über den Knopf klappt gerade nicht. Klick in das Feld und drück Strg+V.', 'Pasting with the button does not work right now. Click the field and press Ctrl+V.'],
    nothing: ['In der Zwischenablage ist kein Text. Kopiere zuerst den Link.', 'There is no text in the clipboard. Copy the link first.'],
  });

  let input: HTMLInputElement;

  async function paste(): Promise<void> {
    let text: string;
    try {
      text = await navigator.clipboard.readText();
    } catch {
      input.focus();
      return toast(t('denied'), { ms: 6000 });
    }
    if (text.trim()) await look(text);
    else toast(t('nothing'));
  }

  function onpaste(e: ClipboardEvent): void {
    const text = e.clipboardData?.getData('text/plain') ?? '';
    // Into the middle of a link it stays a normal paste.
    const all = input.selectionStart === 0 && input.selectionEnd === input.value.length;
    if (!all || !text.trim()) return;
    e.preventDefault();
    void look(text);
  }

  function clear(): void {
    reset();
    input.focus();
  }
</script>

<form class={{ failed: downloads.phase === 'failed' }} onsubmit={(e) => { e.preventDefault(); if (downloads.link.trim()) void look(downloads.link); }}>
  <Link aria-hidden="true" />
  <input
    bind:this={input} bind:value={downloads.link} oninput={() => { if (downloads.phase === 'failed') downloads.phase = 'idle'; }} {onpaste}
    aria-label={t('label')} aria-invalid={downloads.phase === 'failed' || undefined} aria-describedby="link-state" placeholder={t('hint')} autocomplete="off" spellcheck="false" inputmode="url"
  />
  {#if downloads.link}<IconButton label={t('clear')} onclick={clear}><X /></IconButton>{/if}
  {#if downloads.link && downloads.phase === 'idle'}<Button type="submit" variant="primary">{t('search')}</Button>{/if}
  <Button variant={downloads.link ? 'soft' : 'primary'} onclick={() => void paste()}><ClipboardPaste />{t('paste')}</Button>
</form>
<div id="link-state" role="status" class={downloads.phase}>
  {#if downloads.phase === 'looking'}<i></i>{t('looking')}{:else if downloads.phase === 'failed'}{problemText(downloads.problem)}{/if}
</div>

<style>
  form { display: flex; align-items: center; gap: 8px; height: 60px; padding: 0 11px 0 18px; border: 1px solid var(--line); border-radius: var(--r-tile); background: var(--hover); }
  form:focus-within { border-color: var(--accent); }
  .failed, .failed:focus-within { border-color: var(--bad); }
  form > :global(svg) { flex: none; width: 20px; height: 20px; color: var(--muted); }
  input { flex: 1; min-width: 0; height: 100%; padding: 0 6px; border: 0; outline: none; background: transparent; color: var(--text); font-size: 16px; text-overflow: ellipsis; }
  input::placeholder { color: var(--muted); }
  [role='status'] { display: flex; align-items: center; gap: 12px; min-height: 22px; font-weight: 500; }
  [role='status']:is(.idle, .ready) { display: none; }
  i { flex: none; width: 46px; height: 5px; border-radius: 3px; background: linear-gradient(90deg, transparent, var(--accent), transparent) 0 0 / 60% 100% no-repeat, var(--press); animation: sweep 1.3s infinite ease-in-out; }
  @keyframes sweep { from { background-position: -150% 0, 0 0; } to { background-position: 250% 0, 0 0; } }
</style>
