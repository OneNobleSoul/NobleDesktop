<script lang="ts">
  import BellOff from '@lucide/svelte/icons/bell-off';
  import X from '@lucide/svelte/icons/x';
  import { tick } from 'svelte';
  import Button from '$lib/components/Button.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { flushSettings, patch } from '$lib/state/app.svelte';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import { initial } from '$lib/tools/appGlyph';
  import { live } from '$lib/tools/live';
  import type { AppNotification, NotificationState } from '$lib/types';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import { age, groupNotes } from './notes';

  let { hide }: { hide: () => void } = $props();

  const t = translator({
    title: ['Benachrichtigungen', 'Notifications'],
    clear: ['Leeren', 'Clear'], clearAll: ['Alle Benachrichtigungen entfernen', 'Dismiss all notifications'], stop: ['Hier nicht mehr zeigen', 'Stop showing them here'],
    empty: ['Nichts Neues', 'Nothing new'], emptyText: ['Sobald sich ein Programm meldet, steht es hier.', 'As soon as a program has news, you will find it here.'],
    unknown: ['Darf NobleDesktop mitlesen?', 'May NobleDesktop read along?'],
    unknownText: [
      'Windows gibt Benachrichtigungen nur weiter, wenn du es erlaubst. Sie werden hier angezeigt, bleiben auf deinem PC und werden nirgends gespeichert.',
      'Windows only passes notifications on if you allow it. They are shown here, stay on your PC and are not stored anywhere.',
    ],
    allow: ['Erlauben', 'Allow'],
    denied: ['Windows gibt sie nicht weiter', 'Windows does not pass them on'],
    deniedText: [
      'Schalte in den Windows-Einstellungen den Zugriff auf Benachrichtigungen ein, auch für Desktop-Apps. Danach erscheinen sie hier.',
      'Switch on notification access in the Windows settings, also for desktop apps. They will then appear here.',
    ],
    settings: ['Einstellungen öffnen', 'Open settings'],
    unsupported: ['Hier nicht verfügbar', 'Not available here'], unsupportedText: ['Diese Ausgabe von Windows gibt Benachrichtigungen nicht an andere Programme weiter.', 'This edition of Windows does not pass notifications on to other programs.'],
    off: ['Ausschalten', 'Switch off'],
    other: ['Weitere', 'Other'],
    dismiss: ['„{title}“ entfernen', 'Dismiss “{title}”'], dismissApp: ['Alles von {app} entfernen', 'Dismiss everything from {app}'],
    more: ['{n} weitere zeigen', 'Show {n} more'],
    now: ['jetzt', 'now'], minutes: ['{n} Min.', '{n} min'], yesterday: ['gestern', 'yesterday'],
  });
  const SHOWN = 3;

  let known = $state.raw<NotificationState>();
  /** Dismissed here. Windows confirms it with the next list. */
  let gone = $state.raw<ReadonlySet<number>>(new Set());
  let expanded = $state<string[]>([]);
  let asking = $state(false);
  let asked = $state(false);
  let list = $state<HTMLElement>();
  const now = useMinutes();
  /** Windows has no question for some programs and stays undecided. Then its settings are the only way. */
  const access = $derived(known?.access === 'unknown' && asked ? 'denied' : known?.access);
  const groups = $derived(groupNotes(known?.items.filter((n) => !gone.has(n.id)) ?? []));

  const accept = (next: NotificationState): void => void (known = next);
  $effect(() =>
    live(
      'notifications',
      async () => {
        // The switch for this list may still be on its way to the backend, which reads nothing without it.
        await flushSettings();
        return call('notifications_state');
      },
      accept,
    ),
  );

  function when(at: number): string {
    const passed = age(at, now.ms);
    if (passed.kind === 'minutes') return t('minutes', { n: passed.n });
    if (passed.kind === 'today') return formatDate(at, { hour: '2-digit', minute: '2-digit' });
    return passed.kind === 'earlier' ? formatDate(at, { day: 'numeric', month: 'short' }) : t(passed.kind);
  }

  /** `null` removes all, also those that are not in the list yet. */
  async function clear(notes: AppNotification[] | null): Promise<void> {
    const ids = (notes ?? known?.items ?? []).map((n) => n.id);
    const buttons = () => [...(list?.querySelectorAll<HTMLElement>('.x button') ?? [])];
    const at = buttons().indexOf(document.activeElement as HTMLElement);
    gone = new Set([...gone, ...ids]);
    await tick();
    if (at >= 0) {
      const left = buttons();
      (left[Math.min(at, left.length - 1)] ?? list)?.focus();
    }
    const done = await attempt(() => call('notifications_clear', { ids: notes && ids }).then(() => true));
    if (!done) gone = new Set([...gone].filter((id) => !ids.includes(id)));
  }

  async function request(): Promise<void> {
    asking = true;
    const next = await attempt(() => call('notifications_request'));
    if (next) {
      known = next;
      asked = true;
    }
    asking = false;
  }
  const off = () => patch({ modules: { notifications: false } });
  async function openSettings(): Promise<void> {
    if (await attempt(() => call('open_windows_settings', { page: 'privacyNotifications' }).then(() => true))) hide();
  }
</script>

{#snippet message(title: string, text: string, action?: { label: string; run: () => void; primary?: boolean })}
  <div class="message">
    <h3>{title}</h3>
    <p>{text}</p>
    {#if action}<Button variant={action.primary ? 'primary' : 'soft'} disabled={asking} onclick={action.run}>{action.label}</Button>{/if}
  </div>
{/snippet}

<section aria-label={t('title')} aria-busy={!known}>
  <div class="head">
    <h2>{t('title')}</h2>
    {#if groups.length}<Button size="sm" variant="ghost" title={t('clearAll')} aria-label={t('clearAll')} onclick={() => void clear(null)}>{t('clear')}</Button>{/if}
    <IconButton label={t('stop')} size={28} onclick={off}><BellOff /></IconButton>
  </div>
  {#if access === 'unknown'}
    {@render message(t('unknown'), t('unknownText'), { label: t('allow'), run: () => void request(), primary: true })}
  {:else if access === 'denied'}
    {@render message(t('denied'), t('deniedText'), { label: t('settings'), run: () => void openSettings() })}
  {:else if access === 'unsupported'}
    {@render message(t('unsupported'), t('unsupportedText'), { label: t('off'), run: off })}
  {:else if known && !groups.length}
    {@render message(t('empty'), t('emptyText'))}
  {:else if known}
    <div class="list" bind:this={list} tabindex="-1">
      {#each groups as { app, icon, items } (app)}
        <article aria-label={app || t('other')}>
          <h3>
            {#if icon}<img src={icon} alt="" draggable="false" />{:else}<i aria-hidden="true">{initial(app || t('other'))}</i>{/if}
            <span>{app || t('other')}</span>
            {#if items.length > 1}<span class="x"><IconButton label={t('dismissApp', { app: app || t('other') })} size={24} onclick={() => void clear(items)}><X /></IconButton></span>{/if}
          </h3>
          {#each expanded.includes(app) ? items : items.slice(0, SHOWN) as note (note.id)}
            <div class="note">
              <b title={note.title}>{note.title}</b>
              <time datetime={new Date(note.at).toISOString()}>{when(note.at)}</time>
              <span class="x"><IconButton label={t('dismiss', { title: note.title })} size={24} onclick={() => void clear([note])}><X /></IconButton></span>
              {#if note.text}<p>{note.text}</p>{/if}
            </div>
          {/each}
          {#if !expanded.includes(app) && items.length > SHOWN}<Button size="sm" variant="ghost" onclick={() => expanded.push(app)}>{t('more', { n: items.length - SHOWN })}</Button>{/if}
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; height: 100%; }
  .head { flex: none; display: flex; align-items: center; gap: 2px; height: 60px; padding: 0 12px 0 18px; }
  h2 { flex: 1; font: 650 17px/1.2 var(--font-display); }
  .list { flex: 1; min-height: 0; overflow-y: auto; padding: 0 12px 14px; outline: none; }
  article + article { margin-top: 14px; }
  h3 { display: flex; align-items: center; gap: 8px; height: 24px; margin-bottom: 6px; padding: 0 4px 0 6px; font-size: 13px; font-weight: 600; color: var(--muted); }
  h3 > span:first-of-type { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  img, i { flex: none; width: 18px; height: 18px; border-radius: 5px; object-fit: contain; }
  i { display: grid; place-items: center; background: rgb(var(--accent-rgb) / 0.24); color: var(--text); font: 700 11px/1 var(--font-display); }
  .note {
    position: relative; display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 2px 8px; align-items: baseline; padding: 9px 12px 10px;
    border-radius: min(var(--radius), 12px); background: var(--hover);
  }
  .note + .note { margin-top: 4px; }
  b { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; font-weight: 650; }
  time { font-size: 12.5px; color: var(--muted); transition: opacity 0.12s; }
  .note p { grid-column: 1 / -1; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; font-size: 13.5px; line-height: 1.4; white-space: pre-line; overflow-wrap: anywhere; }
  /* The button takes the place of the time, so nothing moves. */
  .note .x { position: absolute; top: 6px; right: 6px; opacity: 0; transition: opacity 0.12s; }
  .note:is(:hover, :focus-within) .x { opacity: 1; }
  .note:is(:hover, :focus-within) time { opacity: 0; }
  article > :global(.btn) { margin-top: 4px; color: var(--muted); }
  .message { flex: 1; display: grid; align-content: center; justify-items: start; gap: 8px; padding: 12px 24px 60px 18px; }
  .message h3 { height: auto; margin: 0; padding: 0; font: 650 18px/1.25 var(--font-display); color: var(--text); }
  .message p { font-size: 14px; line-height: 1.45; color: var(--muted); }
  .message :global(.btn) { margin-top: 8px; }
</style>
