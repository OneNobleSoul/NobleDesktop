<script lang="ts">
  import Gamepad from '@lucide/svelte/icons/gamepad-2';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Select from '$lib/components/Select.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { duration } from '$lib/games/playtime';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Settings } from '$lib/types';
  import { useMinutes } from '$lib/widgets/data/now.svelte';
  import { useGames } from '$lib/widgets/data/sources';
  import Section from '../../parts/Section.svelte';
  import { open } from '../../state/hub.svelte';
  import PlayChart from './PlayChart.svelte';
  import PlayKnown from './PlayKnown.svelte';
  import { ANY } from './profiles';
  import SecondScreen from './SecondScreen.svelte';

  const t = translator({
    idle: ['Gerade läuft kein Spiel', 'No game is running'], off: ['Spiele werden nicht erkannt', 'Games are not recognized'],
    failed: ['Stand unbekannt', 'Status unknown'], loading: ['Einen Moment', 'One moment'],
    idleText: ['Sobald eins startet, zählt die Zeit. Gelesen wird nur die Liste der offenen Programme, dein Spiel bleibt unberührt.', 'The time counts as soon as one starts. Only the list of open programs is read, your game is left alone.'],
    offText: ['Schalte es ein, um deine Spielzeit zu zählen. Gelesen wird nur die Liste der offenen Programme, dein Spiel bleibt unberührt.', 'Switch it on to count your playtime. Only the list of open programs is read, your game is left alone.'],
    failedText: ['Die Spielzeit lässt sich gerade nicht laden.', 'The playtime cannot be loaded right now.'], retry: ['Noch einmal', 'Try again'],
    since: ['Läuft seit {time}', 'Running for {time}'], now: ['Gerade gestartet', 'Just started'],
    notice: ['Spiele erkennen', 'Recognize games'],
    options: ['Während ein Spiel läuft', 'While a game runs'], optionsOff: ['Das gilt erst, wenn Spiele erkannt werden.', 'This only counts once games are recognized.'],
    turbo: ['Turbo einschalten', 'Switch turbo on'], turboHint: ['Geht danach wieder aus. Was er tut, steht unter Aufräumen, Tab Turbo.', 'Goes off again afterwards. What it does is under Clean up, tab Turbo.'],
    turboOwn: ['Spiele mit eigenem Profil richten sich nach ihrem Profil.', 'Games with their own profile follow that profile.'], toTurbo: ['Zu Turbo', 'Go to turbo'],
    rest: ['An eine Pause erinnern', 'Remind of a break'],
    restHint: ['Dein Begleiter sagt es, sobald er nicht im Weg ist, nie über dem Spiel.', 'Your companion says it once it is not in the way, never above the game.'],
    restAlone: ['Das sagt dir dein Begleiter, und der ist gerade ausgeschaltet.', 'Your companion tells you, and it is switched off right now.'],
    never: ['Aus', 'Off'], after: ['nach {time}', 'after {time}'],
    headset: ['Headset für den Begleiter', 'Headset for the companion'], headsetHint: ['Er setzt es auf, wenn du spielst, und danach wieder ab.', 'It puts one on while you play and takes it off afterwards.'],
  });
  const BREAKS = [0, 60, 90, 120, 180];

  const live = useGames();
  const clock = useMinutes();
  const g = $derived(app.settings.games);
  const on = $derived(app.settings.modules.games);
  const withCompanion = $derived(app.settings.modules.companion);
  const game = $derived(on ? live.value.running : null);
  const status = $derived(!on ? 'off' : live.status === 'ready' ? 'idle' : live.status === 'error' ? 'failed' : 'loading');
  const played = $derived(game ? Math.floor((clock.ms - game.since) / 1000) : 0);
  /** A number from a backup can be any other. */
  const breaks = $derived([...new Set([...BREAKS, g.breakMin])].sort((a, b) => a - b));
  const hasOwn = $derived(g.profiles.some(({ game }) => game !== ANY));
  const set = (games: Partial<Settings['games']>) => patch({ games });
</script>

<div class={['state', { on: game }]}>
  <Gamepad />
  <div class="text">
    <!-- Only this is read out by itself, the time below changes every minute. -->
    <strong role="status" aria-busy={status === 'loading'}>{game ? game.name : t(status)}</strong>
    {#if game}<p>{played < 60 ? t('now') : t('since', { time: duration(played) })}</p>{:else if status !== 'loading'}<p>{t(`${status}Text`)}</p>{/if}
  </div>
  {#if status === 'failed'}<Button onclick={live.reload}>{t('retry')}</Button>{/if}
  <div class="switch">
    <span aria-hidden="true">{t('notice')}</span>
    <Toggle checked={on} label={t('notice')} onchange={(games) => patch({ modules: { games } })} />
  </div>
</div>

{#if live.status === 'ready'}<PlayChart days={live.value.days} />{/if}

<div class="body">
  <Section title={t('options')} hint={on ? '' : t('optionsOff')} id="play-options">
    <div>
      <Field label={t('turbo')} hint={hasOwn ? `${t('turboHint')} ${t('turboOwn')}` : t('turboHint')}>
        <Button size="sm" onclick={() => open('cleanup', { tab: 'turbo', section: 'turbo' })}>{t('toTurbo')}</Button>
        <Toggle checked={g.turbo} label={t('turbo')} onchange={(turbo) => set({ turbo })} />
      </Field>
      <Field label={t('rest')} hint={t(withCompanion ? 'restHint' : 'restAlone')}>
        <Select label={t('rest')} value={String(g.breakMin)} options={breaks.map((n) => ({ value: String(n), label: n ? t('after', { time: duration(n * 60) }) : t('never') }))} onchange={(n) => set({ breakMin: Number(n) })} />
      </Field>
      {#if withCompanion}<Field label={t('headset')} hint={t('headsetHint')}><Toggle checked={g.headset} label={t('headset')} onchange={(headset) => set({ headset })} /></Field>{/if}
    </div>
  </Section>
  <SecondScreen />
  <PlayKnown known={live.value.known} />
</div>

<style>
  .state { display: flex; align-items: center; gap: 24px; }
  .state > :global(svg) { flex: none; width: 60px; height: 60px; padding: 14px; border-radius: 50%; background: var(--hover); color: var(--muted); stroke-width: 1.6; transition: background 0.3s, color 0.3s; }
  .on > :global(svg) { background: var(--accent); color: var(--on-accent); }
  .text { flex: 1; min-width: 0; }
  strong { display: block; font: 700 24px/1.2 var(--font-display); overflow-wrap: anywhere; }
  p { max-width: 58ch; margin-top: 4px; color: var(--muted); text-wrap: pretty; }
  .switch { flex: none; display: flex; align-items: center; gap: 12px; color: var(--muted); font-weight: 600; }
  .body { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 34px 56px; align-items: start; }
  @container sheet (max-width: 1020px) { .body { grid-template-columns: minmax(0, 820px); } }
  @container sheet (max-width: 640px) { .state { flex-wrap: wrap; gap: 14px 20px; } .switch { width: 100%; justify-content: space-between; } }
</style>
