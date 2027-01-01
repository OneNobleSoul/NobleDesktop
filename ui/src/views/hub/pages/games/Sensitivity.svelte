<script lang="ts">
  import Copy from '@lucide/svelte/icons/copy';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Select from '$lib/components/Select.svelte';
  import { toast } from '$lib/components/toast.svelte';
  import { CM, cmPerTurn, decimals, DPI, edpi, GAMES, INCH, isOff, lifts, PAD_CM, places, rules, SENS, sensFor, sensGame, type Match, type SensGame } from '$lib/games/sensitivity';
  import { app, patch } from '$lib/state/app.svelte';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';
  import Section from '../../parts/Section.svelte';
  import { copyText } from './copy';
  import NumberField from './NumberField.svelte';
  import PadPicture from './PadPicture.svelte';

  const t = translator({
    title: ['Deine Maus', 'Your mouse'],
    hint: ['Trag ein, womit du gerade spielst. Alles andere rechnet sich daraus.', 'Enter what you play with right now. Everything else follows from it.'],
    game: ['Spiel', 'Game'], sens: ['Empfindlichkeit', 'Sensitivity'], dpi: ['DPI der Maus', 'DPI of the mouse'],
    turn: ['für eine volle Drehung', 'for a full turn'], inches: ['{n} Zoll', '{n} inches'],
    edpi: ['Empfindlichkeit mal DPI', 'Sensitivity times DPI'],
    fits: ['Das passt auf ein Mauspad mit {pad} cm.', 'This fits on a mouse pad of {pad} cm.'],
    once: ['Auf einem Mauspad mit {pad} cm setzt du die Maus dafür einmal neu an.', 'On a mouse pad of {pad} cm you lift the mouse once for it.'],
    often: ['Auf einem Mauspad mit {pad} cm setzt du die Maus dafür {n}-mal neu an.', 'On a mouse pad of {pad} cm you lift the mouse {n} times for it.'],
    same: ['Gleiches Gefühl in anderen Spielen', 'The same feeling in other games'], percent: ['{n} %', '{n}%'],
    copy: ['{value} für {game} kopieren', 'Copy {value} for {game}'],
    faster: ['{n} % schneller, genauer geht es dort nicht', '{n}% faster, the game allows nothing closer'], slower: ['{n} % langsamer, genauer geht es dort nicht', '{n}% slower, the game allows nothing closer'],
    other: ['Andersherum', 'The other way round'],
    want: ['Volle Drehung mit', 'Full turn with'],
    change: ['Gleiches Gefühl mit', 'The same feeling with'],
    answer: ['Dafür in {game}:', 'For that in {game}:'],
    apply: ['Übernehmen', 'Use it'], applied: ['Übernommen: {sens} bei {dpi} DPI', 'Now in use: {sens} at {dpi} DPI'], undo: ['Rückgängig', 'Undo'],
    applyLabel: ['{sens} bei {dpi} DPI übernehmen', 'Use it: {sens} at {dpi} DPI'],
    limits: ['Das gilt beim Umsehen ohne Zielen. Sichtfeld und Zielfernrohre sind nicht eingerechnet.', 'This is for looking around without aiming. Field of view and scopes are not part of it.'],
  });

  const g = $derived(app.settings.games);
  const game = $derived(sensGame(g.sensGame));
  const cm = $derived(cmPerTurn(game, g.sens, g.dpi));
  const options = GAMES.map((id) => ({ value: id, label: rules[id].name }));
  const others = $derived(GAMES.filter((id) => id !== game).map((id) => ({ id, match: sensFor(id, cm, g.dpi) })));
  const sets = $derived(lifts(cm));

  let wantedCm = $state(30);
  // svelte-ignore state_referenced_locally
  let otherDpi = $state(g.dpi === 1600 ? 800 : 1600);
  const forCm = $derived(sensFor(game, wantedCm, g.dpi));
  const forDpi = $derived(sensFor(game, cm, otherDpi));

  const number = (n: number) => formatNumber(n, decimals(n));
  const rounded = (n: number) => number(Number(n.toFixed(n < 100 ? places(n) : 0)));
  const withUnit = (id: SensGame, n: number) => (rules[id].percent ? t('percent', { n: number(n) }) : number(n));
  const off = (match: Match) => t(match.off > 0 ? 'faster' : 'slower', { n: rounded(Math.abs(match.off) * 100) });

  /** Going through the games converts what was entered, not the rounded value of the game before. */
  let trail: Record<'from' | 'to', { game: SensGame; sens: number }> | undefined;
  function choose(next: SensGame): void {
    const from = trail?.to.game === game && trail.to.sens === g.sens ? trail.from : { game, sens: g.sens };
    const sens = next === from.game ? from.sens : sensFor(next, cmPerTurn(from.game, from.sens, g.dpi), g.dpi).value;
    trail = { from, to: { game: next, sens } };
    patch({ games: { sensGame: next, sens } });
  }
  function use(sens: number, dpi: number): void {
    const before = { sensGame: game, sens: g.sens, dpi: g.dpi };
    patch({ games: { sens, dpi } });
    toast(t('applied', { sens: withUnit(game, sens), dpi: formatNumber(dpi) }), { action: { label: t('undo'), run: () => patch({ games: before }) } });
  }
</script>

{#snippet answer(match: Match, dpi: number)}
  <div class="answer" aria-live="polite">
    <p>{t('answer', { game: rules[game].name })} <strong>{withUnit(game, match.value)}</strong>{#if isOff(match)}<small>{off(match)}</small>{/if}</p>
    <Button size="sm" aria-label={t('applyLabel', { sens: withUnit(game, match.value), dpi: formatNumber(dpi) })} disabled={match.value === g.sens && dpi === g.dpi} onclick={() => use(match.value, dpi)}>{t('apply')}</Button>
  </div>
{/snippet}

<Section title={t('title')} hint={t('hint')} id="sensitivity">
  <div class="inputs">
    <div><span>{t('game')}</span><Select label={t('game')} value={game} {options} onchange={choose} /></div>
    <div><span>{t('sens')}</span><NumberField label={t('sens')} value={g.sens} limits={SENS} unit={rules[game].percent ? '%' : ''} onchange={(sens) => patch({ games: { sens } })} /></div>
    <div><span>{t('dpi')}</span><NumberField label={t('dpi')} value={g.dpi} limits={{ ...DPI, whole: true }} onchange={(dpi) => patch({ games: { dpi } })} /></div>
  </div>
  <div class="result">
    <div class="numbers" aria-live="polite">
      <p><strong>{formatNumber(cm, places(cm))} cm</strong>{t('turn')}<small>{t('inches', { n: formatNumber(cm / INCH, places(cm / INCH)) })}</small></p>
      <p><strong>{rounded(edpi(g.sens, g.dpi))} eDPI</strong>{t('edpi')}</p>
      <p>{t(sets === 0 ? 'fits' : sets === 1 ? 'once' : 'often', { pad: PAD_CM, n: formatNumber(sets) })}</p>
    </div>
    <PadPicture {cm} />
  </div>
</Section>

<div class="columns">
  <Section title={t('same')}>
    <ul>
      {#each others as { id, match } (id)}
        {const name = $derived(rules[id].name)}
        <li>
          <span>{name}{#if isOff(match)}<small>{off(match)}</small>{/if}</span>
          <strong>{withUnit(id, match.value)}</strong>
          <IconButton label={t('copy', { value: number(match.value), game: name })} onclick={() => copyText(String(match.value))}><Copy /></IconButton>
        </li>
      {/each}
    </ul>
  </Section>
  <Section title={t('other')}>
    <div class="helper">
      <Field label={t('want')}><NumberField label={t('want')} value={wantedCm} limits={CM} unit="cm" onchange={(value) => (wantedCm = value)} /></Field>
      {@render answer(forCm, g.dpi)}
    </div>
    <div class="helper">
      <Field label={t('change')}><NumberField label={t('change')} value={otherDpi} limits={{ ...DPI, whole: true }} unit="DPI" onchange={(value) => (otherDpi = value)} /></Field>
      {@render answer(forDpi, otherDpi)}
    </div>
  </Section>
</div>
<p class="limits">{t('limits')}</p>

<style>
  .inputs { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); align-items: start; gap: 16px; }
  .inputs > div { display: grid; gap: 6px; }
  .inputs span { color: var(--muted); font-size: 13px; font-weight: 600; }
  .inputs :global(select) { width: 100%; max-width: none; }
  .result { display: grid; grid-template-columns: minmax(190px, 1fr) minmax(0, 440px); align-items: center; gap: 40px; margin-top: 12px; }
  .numbers { display: grid; gap: 14px; color: var(--muted); }
  .numbers p { text-wrap: pretty; }
  .numbers strong { display: block; color: var(--text); font: 700 30px/1.15 var(--font-display); letter-spacing: -0.02em; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .numbers p + p strong { font-size: 20px; }
  small { display: block; color: var(--muted); font-size: 13px; }
  .columns { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); align-items: start; gap: 34px 56px; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 12px; min-height: 44px; padding: 5px 0; }
  li + li { border-top: 1px solid var(--line); }
  li > span { flex: 1; min-width: 0; }
  li strong { font-weight: 680; font-size: 16px; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .helper :global(.control) { flex: none; width: 132px; }
  .helper :global(.control > div) { width: 100%; }
  .helper + .helper { padding-top: 10px; border-top: 1px solid var(--line); }
  .answer { display: flex; align-items: center; justify-content: space-between; gap: 16px; }
  .answer strong { font-weight: 680; font-size: 16px; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .limits { color: var(--muted); font-size: 13px; }
  @container sheet (max-width: 800px) {
    .columns { grid-template-columns: minmax(0, 1fr); }
    .result { gap: 28px; }
  }
</style>
