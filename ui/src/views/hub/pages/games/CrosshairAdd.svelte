<script lang="ts">
  import ClipboardPaste from '@lucide/svelte/icons/clipboard-paste';
  import Plus from '@lucide/svelte/icons/plus';
  import Button from '$lib/components/Button.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { check, MAX_CROSSHAIRS } from '$lib/games/crosshair';
  import CrosshairScene from '$lib/games/CrosshairScene.svelte';
  import CrosshairView from '$lib/games/CrosshairView.svelte';
  import type { Scene } from '$lib/games/scenes';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Crosshair } from '$lib/types';

  interface Props { scene: Scene; list: Crosshair[]; /** For a crosshair without a name. */ fallback: string; onadd: (name: string, code: string) => void }
  let { scene, list, fallback, onadd }: Props = $props();
  const t = translator({
    code: ['Code des Fadenkreuzes', 'Code of the crosshair'], hint: ['Code einfügen, etwa 0;P;c;5;h;0', 'Paste a code, like 0;P;c;5;h;0'],
    name: ['Name', 'Name'], add: ['Hinzufügen', 'Add'],
    start: ['Das ist kein Code für ein Fadenkreuz. Er beginnt mit einer 0 und einem Semikolon.', 'This is not a code of a crosshair. It starts with a 0 and a semicolon.'],
    characters: ['In einem Code stehen nur Buchstaben, Zahlen, Punkte und Semikolons. Kopier ihn am besten noch einmal.', 'A code only has letters, numbers, dots and semicolons. It is best to copy it again.'],
    pairs: ['Der Code ist nicht vollständig. Kopier ihn am besten noch einmal.', 'The code is not complete. It is best to copy it again.'],
    long: ['Der Code ist zu lang.', 'The code is too long.'],
    known: ['Den Code hast du schon, er heißt „{name}“.', 'You have this code already, it is called “{name}”.'],
    full: ['Mehr als {max} Fadenkreuze gehen nicht. Lösche zuerst eins.', 'There can be at most {max} crosshairs. Delete one first.'],
  });

  let input = $state('');
  let name = $state('');
  // Codes have no spaces, but they often come with some from chats and web pages, also with ones that have no width.
  const code = $derived(input.replace(/[\s\u200b-\u200d\u2060]/g, ''));
  const result = $derived(check(code));
  const profile = $derived(typeof result === 'string' ? null : result);
  const known = $derived(list.find((c) => c.code === code));
  const isFull = $derived(list.length >= MAX_CROSSHAIRS);
  const error = $derived.by(() => {
    if (!code) return '';
    if (typeof result === 'string') return t(result);
    if (known) return t('known', { name: known.name });
    return isFull ? t('full', { max: MAX_CROSSHAIRS }) : '';
  });

  function add(e: SubmitEvent): void {
    e.preventDefault();
    if (!code || error) return;
    onadd(name.trim(), code);
    input = name = '';
  }
</script>

<form onsubmit={add}>
  <div class="picture">
    {#if profile}<CrosshairScene {scene}><CrosshairView {profile} zoom={4} /></CrosshairScene>{:else}<ClipboardPaste />{/if}
  </div>
  <div class="fields">
    <TextField bind:value={input} label={t('code')} placeholder={t('hint')} {error} class="code" />
    <TextField bind:value={name} label={t('name')} placeholder={fallback} maxlength={60} />
    <Button type="submit" variant="primary" disabled={!code || !!error}><Plus />{t('add')}</Button>
  </div>
</form>

<style>
  form { display: flex; align-items: center; gap: 16px; }
  .picture { position: relative; flex: none; display: grid; place-items: center; width: 124px; height: 84px; border-radius: var(--r-tile); background: var(--hover); color: var(--muted); overflow: hidden; }
  .picture > :global(svg) { width: 24px; height: 24px; stroke-width: 1.6; }
  .fields { flex: 1; display: grid; grid-template-columns: minmax(0, 1fr) 190px auto; align-items: start; gap: 8px; min-width: 0; }
  .fields :global(input), .fields :global(.btn) { height: 40px; }
  .fields :global(.code input) { font: 13px 'JetBrains Mono Variable', monospace; font-variant-ligatures: none; }
  @container sheet (max-width: 800px) {
    .fields { grid-template-columns: minmax(0, 1fr) auto; }
    .fields :global(.code) { grid-column: 1 / -1; }
  }
</style>
