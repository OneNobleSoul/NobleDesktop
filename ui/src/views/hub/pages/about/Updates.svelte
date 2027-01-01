<script lang="ts">
  // Newer versions: what is known, asking now, and installing. `watchUpdate` runs in the navigation.
  import Button from '$lib/components/Button.svelte';
  import { attempt, translated } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { formatDate, translator } from '$lib/state/i18n.svelte';
  import { update } from '$lib/state/update.svelte';
  import type { UpdateStep } from '$lib/types';
  import Section from '../../parts/Section.svelte';
  import { hub } from '../../state/hub.svelte';

  const t = translator({
    title: ['Updates', 'Updates'],
    never: ['Noch nicht nach Updates gesucht.', 'Not checked for updates yet.'],
    current: ['Du hast die neueste Version. Zuletzt geprüft: {when}', 'You have the newest version. Last checked: {when}'],
    there: ['Version {v} ist da.', 'Version {v} is available.'],
    closes: ['NobleDesktop schließt sich dafür kurz und öffnet sich danach wieder.', 'NobleDesktop closes briefly and opens again afterwards.'],
    check: ['Jetzt suchen', 'Check now'], install: ['Installieren', 'Install'], news: ['Was ist neu?', 'What is new?'], page: ['Zur Downloadseite', 'Go to the download page'],
  });
  const working = translator({
    checking: ['Sucht nach Updates', 'Checking for updates'],
    downloading: ['Update wird geladen und geprüft', 'Downloading and checking the update'],
    starting: ['Update wird gestartet', 'Starting the update'],
  } satisfies Record<Exclude<UpdateStep, 'idle'>, [string, string]>);

  /** Until the first release this is the normal answer and not an error. */
  const NOTHING = 'no release has been published yet';
  let isNothing = $state(false);

  const busy = $derived(update.step !== 'idle');
  const text = $derived.by(() => {
    if (update.step !== 'idle') return working(update.step);
    if (update.version) return t('there', { v: update.version });
    if (isNothing) return translated(NOTHING);
    return update.checkedAt ? t('current', { when: formatDate(update.checkedAt, { dateStyle: 'medium', timeStyle: 'short' }) }) : t('never');
  });
  async function check(): Promise<void> {
    isNothing = false;
    try {
      await call('update_check');
    } catch (e) {
      if (!(e instanceof Error) || e.message !== NOTHING) throw e;
      isNothing = true;
    }
  }
  $effect(() => {
    // Chosen in the quick search.
    if (hub.tabs.about !== 'check') return;
    delete hub.tabs.about;
    void attempt(check);
  });
  const visit = () => void attempt(() => call('open_url', { url: update.page }));
</script>

<Section title={t('title')} id="updates">
  <p role="status">{text}</p>
  <div>
    {#if update.version && update.canInstall}
      <Button variant="primary" disabled={busy} onclick={() => void attempt(() => call('update_install'))}>{t('install')}</Button>
      {#if update.page}<Button onclick={visit}>{t('news')}</Button>{/if}
    {:else if update.version && update.page}
      <Button variant="primary" onclick={visit}>{t('page')}</Button>
    {/if}
    <Button variant={update.version ? 'ghost' : 'soft'} disabled={busy} onclick={() => void attempt(check)}>{t('check')}</Button>
  </div>
  {#if update.version && update.canInstall}<small>{t('closes')}</small>{/if}
</Section>

<style>
  div { display: flex; flex-wrap: wrap; gap: 8px; }
  small { color: var(--muted); font-size: 13px; }
</style>
