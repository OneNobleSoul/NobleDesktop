<script lang="ts">
  import Zap from '@lucide/svelte/icons/zap';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call, on } from '$lib/ipc';
  import { app, flushSettings, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Settings, TurboState } from '$lib/types';
  import Chips from '../../parts/Chips.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    off: ['Turbo ist aus', 'Turbo is off'], on: ['Turbo läuft', 'Turbo is on'],
    offText: ['Für Spiele, Videoschnitt und alles, was den ganzen PC braucht. Beim Ausschalten ist alles wieder wie vorher.', 'For games, video editing and anything that needs the whole PC. Switching it off puts everything back.'],
    onText: ['Energiesparplan: {plan}', 'Power plan: {plan}'],
    start: ['Turbo einschalten', 'Switch turbo on'], stop: ['Turbo ausschalten', 'Switch turbo off'],
    does: ['Was Turbo tut', 'What turbo does'],
    plan: ['Energieplan auf Höchstleistung', 'Power plan to high performance'], planHint: ['Dein jetziger Plan wird gemerkt und kommt danach zurück.', 'Your current plan is remembered and comes back afterwards.'],
    visuals: ['Hintergrund und Effekte anhalten', 'Pause wallpaper and effects'],
    auto: ['Von selbst bei Vollbild', 'By itself in fullscreen'], autoHint: ['Schaltet ein, sobald ein Spiel den ganzen Bildschirm nutzt.', 'Switches on as soon as a game uses the whole screen.'],
    close: ['Diese Programme beenden', 'Quit these programs'], closeHint: ['Sie werden höflich gebeten, sich zu schließen. Ungesichertes fragt nach, nichts wird abgewürgt.', 'They are asked politely to close. Unsaved work asks first, nothing gets killed.'],
    placeholder: ['Zum Beispiel onedrive.exe', 'For example onedrive.exe'], none: ['Kein Programm wird beendet.', 'No program is closed.'],
  });

  let turbo = $state<TurboState>({ on: false, plan: '' });
  let busy = $state(false);
  const s = $derived(app.settings.turbo);
  const set = (part: Partial<Settings['turbo']>) => patch({ turbo: part });

  $effect(() => {
    void attempt(() => call('turbo_state')).then((state) => state && (turbo = state));
    return on('turbo', (state) => (turbo = state));
  });

  async function toggle(): Promise<void> {
    busy = true;
    await flushSettings();
    const next = await attempt(() => call('turbo_set', { on: !turbo.on }));
    if (next) turbo = next;
    busy = false;
  }
</script>

<div class={['state', { on: turbo.on }]}>
  <Zap />
  <div>
    <strong>{t(turbo.on ? 'on' : 'off')}</strong>
    <p>{turbo.on ? t('onText', { plan: turbo.plan }) : t('offText')}</p>
  </div>
  <Button variant={turbo.on ? 'soft' : 'primary'} disabled={busy} onclick={() => void toggle()}>{t(turbo.on ? 'stop' : 'start')}</Button>
</div>

<div class="body">
  <Section title={t('does')} id="turbo">
    <div>
      <Field label={t('plan')} hint={t('planHint')}><Toggle checked={s.highPerformancePlan} label={t('plan')} onchange={(highPerformancePlan) => set({ highPerformancePlan })} /></Field>
      <Field label={t('visuals')}><Toggle checked={s.pauseVisuals} label={t('visuals')} onchange={(pauseVisuals) => set({ pauseVisuals })} /></Field>
      <Field label={t('auto')} hint={t('autoHint')}><Toggle checked={s.autoFullscreen} label={t('auto')} onchange={(autoFullscreen) => set({ autoFullscreen })} /></Field>
    </div>
  </Section>
  <Section title={t('close')} hint={t('closeHint')} id="turbo-apps">
    <Chips values={s.closeApps} label={t('close')} placeholder={t('placeholder')} empty={t('none')} parse={(input) => ({ value: input.trim().toLowerCase() })} onchange={(closeApps) => set({ closeApps })} />
  </Section>
</div>

<style>
  .state { display: flex; align-items: center; gap: 24px; }
  .state > :global(svg) { flex: none; width: 60px; height: 60px; padding: 14px; border-radius: 50%; background: var(--hover); color: var(--muted); stroke-width: 1.6; transition: background 0.3s, color 0.3s; }
  .on > :global(svg) { background: var(--accent); color: var(--on-accent); fill: currentColor; }
  .state div { flex: 1; }
  .state :global(.btn) { height: 44px; padding: 0 22px; font-size: 15px; }
  strong { font: 700 24px/1.2 var(--font-display); }
  p { max-width: 58ch; margin-top: 4px; color: var(--muted); text-wrap: pretty; }
  .body { display: grid; grid-template-columns: minmax(0, 1fr); gap: 34px; max-width: 820px; }
</style>
