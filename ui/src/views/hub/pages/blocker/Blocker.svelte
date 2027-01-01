<script lang="ts">
  import ShieldBan from '@lucide/svelte/icons/shield-ban';
  import Button from '$lib/components/Button.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, flushSettings, patch } from '$lib/state/app.svelte';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';
  import Chips from '../../parts/Chips.svelte';
  import Page from '../../parts/Page.svelte';
  import Pill from '../../parts/Pill.svelte';
  import Section from '../../parts/Section.svelte';
  import { hasPreset, parseDomain, sameDomains, togglePreset, type PresetId } from './domains';

  const t = translator({
    title: ['Websperre', 'Site blocker'],
    lead: ['Sperrt Webseiten in jedem Browser, bis du sie wieder freigibst.', 'Blocks websites in every browser until you release them.'],
    off: ['Nichts gesperrt', 'Nothing blocked'], active: ['{n} Seiten gesperrt', '{n} sites blocked'], active1: ['Eine Seite gesperrt', 'One site blocked'],
    offText: ['Such dir unten eine Vorlage aus oder trag eigene Seiten ein.', 'Pick a preset below or enter your own sites.'],
    activeText: ['Die Sperre gilt, auch wenn NobleDesktop nicht läuft.', 'The block holds even when NobleDesktop is not running.'],
    ready: ['{n} Seiten stehen auf der Liste und sind noch erreichbar.', '{n} sites are on the list and can still be reached.'],
    pending: ['Deine Änderungen gelten erst, wenn du sie übernimmst.', 'Your changes only count once you apply them.'],
    block: ['Liste sperren', 'Block the list'], apply: ['Übernehmen', 'Apply'], release: ['Alles freigeben', 'Release all'], waiting: ['Windows fragt nach', 'Windows is asking'],
    applied: ['Die Sperre ist aktualisiert. Offene Tabs bitte neu laden.', 'The block is up to date. Please reload open tabs.'],
    presets: ['Vorlagen', 'Presets'],
    social: ['Soziale Netze', 'Social media'], video: ['Video', 'Video'], news: ['Nachrichten', 'News'], shopping: ['Einkaufen', 'Shopping'], games: ['Spiele', 'Games'],
    list: ['Gesperrte Seiten', 'Blocked sites'], listHint: ['www und die nackte Adresse werden zusammen gesperrt.', 'www and the bare address are blocked together.'],
    placeholder: ['Zum Beispiel example.org', 'For example example.org'], empty: ['Die Liste ist leer.', 'The list is empty.'],
    invalid: ['Das ist keine Webadresse.', 'That is not a web address.'],
    how: ['Wie das funktioniert', 'How it works'],
    howText: ['NobleDesktop trägt die Seiten in die hosts-Datei von Windows ein. Der PC findet sie dann nicht mehr. Diese Datei darf nur ein Administrator ändern, deshalb fragt Windows bei jedem Übernehmen nach. Andere Einträge in der Datei bleiben, wie sie sind.', 'NobleDesktop enters the sites into the hosts file of Windows. The PC can then no longer find them. Only an administrator may change this file, so Windows asks each time you apply. Other entries in the file stay as they are.'],
    limits: ['Browser mit eigenem verschlüsseltem DNS können die Sperre umgehen. Schalte „Sicheres DNS“ dort aus, wenn eine Seite trotzdem lädt.', 'Browsers with their own encrypted DNS can get around the block. Switch off “Secure DNS” there if a site still loads.'],
  });

  let active = $state.raw<string[]>([]);
  let busy = $state(false);
  const domains = $derived(app.settings.blocker.domains);
  const pending = $derived(!sameDomains(active, domains));
  const ids: PresetId[] = ['social', 'video', 'news', 'shopping', 'games'];
  const status = $derived(!pending ? t(active.length ? 'activeText' : 'offText') : active.length ? t('pending') : t('ready', { n: formatNumber(domains.length) }));
  const save = (next: string[]) => patch({ blocker: { domains: next } });

  $effect(() => {
    void attempt(() => call('blocker_state')).then((s) => s && (active = s.active));
  });

  /** Releasing everything keeps the list, so it can be blocked again with one click. */
  async function apply(next: string[]): Promise<void> {
    busy = true;
    await flushSettings();
    const state = await attempt(() => call('blocker_apply', { domains: next }));
    if (state) {
      active = state.active;
      toast(t('applied'));
    }
    busy = false;
  }
  const parse = (input: string) => {
    const value = parseDomain(input);
    return value ? { value } : { error: t('invalid') };
  };
</script>

<Page title={t('title')} lead={t('lead')}>
  <div class={['state', { on: active.length > 0 }]}>
    <ShieldBan />
    <div role="status">
      <strong>{active.length === 0 ? t('off') : active.length === 1 ? t('active1') : t('active', { n: formatNumber(active.length) })}</strong>
      <p>{status}</p>
    </div>
    {#if active.length}<Button variant="ghost" disabled={busy} onclick={() => void apply([])}>{t('release')}</Button>{/if}
    {#if pending}<Button variant="primary" disabled={busy} onclick={() => void apply($state.snapshot(domains))}>{t(busy ? 'waiting' : active.length ? 'apply' : 'block')}</Button>{/if}
  </div>

  <div class="columns">
    <div class="column">
      <Section title={t('presets')} id="presets">
        <div class="presets">{#each ids as id (id)}<Pill pressed={hasPreset(domains, id)} onclick={() => save(togglePreset(domains, id))}>{t(id)}</Pill>{/each}</div>
      </Section>
      <Section title={t('list')} hint={t('listHint')} id="domains">
        <Chips values={domains} label={t('list')} placeholder={t('placeholder')} empty={t('empty')} {parse} onchange={save} />
      </Section>
    </div>
    <Section title={t('how')}>
      <p>{t('howText')}</p>
      <p>{t('limits')}</p>
    </Section>
  </div>
</Page>

<style>
  .state { display: flex; align-items: center; gap: 24px; }
  .state > :global(svg) { flex: none; width: 60px; height: 60px; padding: 14px; border-radius: 50%; background: var(--hover); color: var(--muted); stroke-width: 1.6; transition: background 0.3s, color 0.3s; }
  .on > :global(svg) { background: var(--accent); color: var(--on-accent); }
  .state div { flex: 1; }
  .state :global(.btn) { height: 44px; padding: 0 22px; font-size: 15px; }
  strong { font: 700 24px/1.2 var(--font-display); }
  p { color: var(--muted); max-width: 60ch; text-wrap: pretty; }
  .state p { margin-top: 4px; }
  .columns { display: grid; grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr); gap: 34px 56px; align-items: start; }
  .column { display: grid; grid-template-columns: minmax(0, 1fr); gap: 34px; }
  .presets { display: flex; flex-wrap: wrap; gap: 8px; }
  @container sheet (max-width: 860px) { .columns { grid-template-columns: minmax(0, 1fr); } }
</style>
