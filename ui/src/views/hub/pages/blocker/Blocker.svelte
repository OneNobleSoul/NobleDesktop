<script lang="ts">
  import ShieldBan from '@lucide/svelte/icons/shield-ban';
  import Button from '$lib/components/Button.svelte';
  import { attempt, toast } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { app, flushSettings, patch } from '$lib/state/app.svelte';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';
  import type { BlockerState } from '$lib/types';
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
    ready1: ['Eine Seite steht auf der Liste und ist noch erreichbar.', 'One site is on the list and can still be reached.'],
    pending: ['Deine Änderungen gelten erst, wenn du sie übernimmst.', 'Your changes only count once you apply them.'],
    block: ['Liste sperren', 'Block the list'], apply: ['Übernehmen', 'Apply'], release: ['Alles freigeben', 'Release all'], waiting: ['Windows fragt nach', 'Windows is asking'],
    unknown: ['Stand unbekannt', 'Status unknown'], unknownText: ['Die hosts-Datei von Windows lässt sich gerade nicht lesen.', 'The hosts file of Windows cannot be read right now.'], retry: ['Nochmal versuchen', 'Try again'],
    loading: ['Einen Moment', 'One moment'],
    applied: ['Die Sperre ist aktualisiert. Offene Tabs bitte neu laden.', 'The block is up to date. Please reload open tabs.'],
    presets: ['Vorlagen', 'Presets'],
    social: ['Soziale Netze', 'Social media'], video: ['Video', 'Video'], news: ['Nachrichten', 'News'], shopping: ['Einkaufen', 'Shopping'], games: ['Spiele', 'Games'],
    list: ['Gesperrte Seiten', 'Blocked sites'], listHint: ['www und die nackte Adresse werden zusammen gesperrt.', 'www and the bare address are blocked together.'],
    placeholder: ['Zum Beispiel example.org', 'For example example.org'], empty: ['Die Liste ist leer.', 'The list is empty.'],
    invalid: ['Das ist keine Webadresse.', 'That is not a web address.'],
    how: ['Wie das funktioniert', 'How it works'],
    howText: ['NobleDesktop trägt die Seiten in die hosts-Datei von Windows ein. Der PC findet sie dann nicht mehr. Diese Datei darf nur ein Administrator ändern, deshalb fragt Windows bei jedem Übernehmen nach. Andere Einträge in der Datei bleiben, wie sie sind.', 'NobleDesktop enters the sites into the hosts file of Windows. The PC can then no longer find them. Only an administrator may change this file, so Windows asks each time you apply. Other entries in the file stay as they are.'],
    first: ['Beim ersten Mal legt NobleDesktop dafür ein kleines Programm unter {path} ab. Nur dieses Programm bekommt Administratorrechte, NobleDesktop selbst nicht.', 'The first time, NobleDesktop puts a small program at {path} for this. Only that program gets administrator rights, not NobleDesktop itself.'],
    check: ['Wenn Windows nachfragt, muss unter „Weitere Details“ {path} stehen. Steht dort etwas anderes, lehn ab.', 'When Windows asks, “More details” must show {path}. If it shows something else, decline.'],
    stays: ['Das kleine Programm bleibt liegen, auch wenn nichts gesperrt ist. „Alles zurücksetzen“ in den Einstellungen und die Deinstallation entfernen es.', 'The small program stays, even when nothing is blocked. “Put everything back” in the settings and uninstalling remove it.'],
    limits: ['Browser mit eigenem verschlüsseltem DNS können die Sperre umgehen. Schalte „Sicheres DNS“ dort aus, wenn eine Seite trotzdem lädt.', 'Browsers with their own encrypted DNS can get around the block. Switch off “Secure DNS” there if a site still loads.'],
  });

  /** Null until the first answer, so the page claims nothing it does not know. */
  let info = $state.raw<BlockerState | null>(null);
  let failed = $state(false);
  let asking = $state<'apply' | 'release' | null>(null);
  const active = $derived(info?.active ?? []);
  const domains = $derived(app.settings.blocker.domains);
  const pending = $derived(!sameDomains(active, domains));
  const ids: PresetId[] = ['social', 'video', 'news', 'shopping', 'games'];
  const heading = $derived(!info ? t(failed ? 'unknown' : 'loading') : !active.length ? t('off') : active.length === 1 ? t('active1') : t('active', { n: formatNumber(active.length) }));
  const status = $derived(
    !info ? (failed ? t('unknownText') : '')
    : !pending ? t(active.length ? 'activeText' : 'offText')
    : active.length ? t('pending')
    : domains.length === 1 ? t('ready1') : t('ready', { n: formatNumber(domains.length) }),
  );
  /** Text before and after the path of the helper. Without a path there is nothing to say about it. */
  const helper = $derived(info?.helper ? t(info.ready ? 'check' : 'first', { path: '\n' }).split('\n') : null);
  const save = (next: string[]) => patch({ blocker: { domains: next } });

  async function load(): Promise<void> {
    const state = await attempt(() => call('blocker_state'));
    failed = !state;
    info = state ?? null;
  }
  $effect(() => void load());

  /** Releasing everything keeps the list, so it can be blocked again with one click. */
  async function apply(next: string[]): Promise<void> {
    asking = next.length ? 'apply' : 'release';
    await flushSettings();
    const state = await attempt(() => call('blocker_apply', { domains: next }));
    if (state) {
      info = state;
      toast(t('applied'));
    } else {
      await load();
    }
    asking = null;
  }
  const parse = (input: string) => {
    const value = parseDomain(input);
    return value ? { value } : { error: t('invalid') };
  };
</script>

<Page title={t('title')} lead={t('lead')}>
  <div class={['state', { on: active.length > 0 }]}>
    <ShieldBan />
    <div role="status" aria-busy={!info && !failed}>
      <strong>{heading}</strong>
      <p>{status}</p>
    </div>
    {#if failed}<Button onclick={() => void load()}>{t('retry')}</Button>{/if}
    {#if active.length}<Button variant="ghost" disabled={!!asking} onclick={() => void apply([])}>{t(asking === 'release' ? 'waiting' : 'release')}</Button>{/if}
    {#if info && pending && domains.length}<Button variant="primary" disabled={!!asking} onclick={() => void apply($state.snapshot(domains))}>{t(asking === 'apply' ? 'waiting' : active.length ? 'apply' : 'block')}</Button>{/if}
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
      {#if helper}
        <p>{helper[0]}<code class="selectable">{info?.helper}</code>{helper[1]}</p>
        {#if info?.ready && !active.length}<p>{t('stays')}</p>{/if}
      {/if}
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
  code { font: 0.92em 'JetBrains Mono Variable', monospace; color: var(--text); overflow-wrap: anywhere; }
  .columns { display: grid; grid-template-columns: minmax(0, 1.4fr) minmax(0, 1fr); gap: 34px 56px; align-items: start; }
  .column { display: grid; grid-template-columns: minmax(0, 1fr); gap: 34px; }
  .presets { display: flex; flex-wrap: wrap; gap: 8px; }
  @container sheet (max-width: 860px) { .columns { grid-template-columns: minmax(0, 1fr); } }
</style>
