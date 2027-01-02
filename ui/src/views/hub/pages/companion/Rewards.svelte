<script lang="ts">
  // Treats for focus, water and habits, and what they have brought so far.
  import Droplet from '@lucide/svelte/icons/droplet';
  import Timer from '@lucide/svelte/icons/timer';
  import type { Rewards } from '$lib/companion/rewards.svelte';
  import { skinDef } from '$lib/companion/skins';
  import { treatFor } from '$lib/companion/toys/treat';
  import { TREAT_ART } from '$lib/companion/toys/treat-art';
  import Treat from '$lib/companion/toys/Treat.svelte';
  import { nameOf, plain } from '$lib/companion/wear/names';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import { attempt } from '$lib/components/toast.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { call, type DeepPartial } from '$lib/ipc';
  import { app, enabled, flushSettings, patch } from '$lib/state/app.svelte';
  import { formatNumber, local, translator } from '$lib/state/i18n.svelte';
  import { NECK_WEAR, TOYS, type Companion, type CompanionToy, type LocalText, type Wear } from '$lib/types';
  import Section from '../../parts/Section.svelte';
  import Still from './Still.svelte';

  interface Props {
    earned: Rewards;
    /** The animal in the pictures, and the one that puts things on. */
    pet: Companion;
    set: (change: DeepPartial<Companion>) => void;
  }
  let { earned, pet, set }: Props = $props();

  const t = translator({
    title: ['Belohnungen', 'Rewards'],
    lead: [
      'Fokus, Wasser und Gewohnheiten bringen Leckerli. Damit kommen neue Hüte und Spielsachen dazu. Verlieren kannst du nichts davon.',
      'Focus, water and habits earn treats. They bring new hats and toys. You cannot lose any of it.',
    ],
    one: ['{n} Leckerli gesammelt', '{n} treat earned'], many: ['{n} Leckerli gesammelt', '{n} treats earned'],
    next: ['Noch {n} bis: {thing}', '{n} more until: {thing}'], all: ['Alles ist freigeschaltet.', 'Everything is unlocked.'],
    things: ['Was es gibt', 'What there is'], from: ['ab {n}', 'from {n}'],
    wear: ['Anziehen', 'Put on'], off: ['Ausziehen', 'Take off'], play: ['Damit spielen', 'Play with it'],
    how: ['So gibt es Leckerli', 'How to earn treats'],
    focus: ['Fokus: 1 je 10 Minuten, bis 12 am Tag', 'Focus: 1 per 10 minutes, up to 12 a day'],
    habits: ['Gewohnheit geschafft: 1, Wasser: 2, zusammen bis 8 am Tag', 'Habit done: 1, water: 2, together up to 8 a day'],
    feed: ['Füttern darfst du weiter, so oft du willst.', 'You can still feed it as often as you like.'],
    collect: ['Leckerli sammeln', 'Earn treats'], collectHint: ['Aus: Es wird nichts mehr gezählt. Was du schon hast, bleibt.', 'Off: nothing is counted any more. What you have stays.'],
    failed: ['Die Leckerli lassen sich nicht laden.', 'The treats cannot be loaded.'], retry: ['Noch einmal', 'Try again'],
  });

  interface Thing { id: string; at: number; name: LocalText; isOpen: boolean; toy?: CompanionToy; part: 'head' | 'neck'; wear: Wear; label: string; run: () => void }

  const on = $derived(app.settings.companion.rewards);
  const known = $derived(earned.state);
  const treat = $derived(treatFor(skinDef(pet.skin).species));
  const total = $derived(t(known?.total === 1 ? 'one' : 'many').split('{n}') as [string, string]);
  const things = $derived((known?.unlocks ?? []).flatMap(({ id, at }): Thing[] => {
    const name = nameOf(id);
    if (!name) return [];
    const toy = TOYS.find((each) => each === id);
    const part = (NECK_WEAR as readonly string[]).includes(id) ? 'neck' : 'head';
    const isWorn = pet.wear[part] === id;
    const piece = { [part]: id } as Partial<Wear>;
    return [{
      id, at, name, toy, part, isOpen: earned.isUnlocked(id), wear: { ...pet.wear, ...piece },
      label: t(toy ? 'play' : isWorn ? 'off' : 'wear'),
      run: () => (toy ? void play(toy) : set({ wear: isWorn ? { [part]: 'none' } : piece })),
    }];
  }));

  async function play(toy: CompanionToy): Promise<void> {
    patch({ companion: { toy } });
    // The animal reads in the settings what it gets.
    await flushSettings();
    await attempt(() => call('companion_do', { act: 'ball' }));
  }
</script>

<Section title={t('title')} hint={on ? t('lead') : ''} id="rewards">
  {#if on && earned.failed}
    <div class="failed"><p>{t('failed')}</p><Button size="sm" onclick={() => earned.reload()}>{t('retry')}</Button></div>
  {:else if on && known}
    {const text = $derived(earned.next ? t('next', { n: formatNumber(earned.next.at - known.total), thing: plain(nameOf(earned.next.id) ?? '') }) : t('all'))}
    <div class="total">
      <span class="treat" aria-hidden="true"><Treat kind={treat} x={26} y={26} size={(200 * 52) / (TREAT_ART[treat].ends[1] - TREAT_ART[treat].ends[0])} turn={-14} air /></span>
      <p class="sum">{total[0]}<strong>{formatNumber(known.total)}</strong>{total[1]}</p>
      {#if earned.next}
        <div class="bar" role="progressbar" aria-label={text} aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.round(earned.progress * 100)}><i style:transform="scaleX({earned.progress})"></i></div>
      {/if}
      <p class="next">{text}</p>
    </div>

    <ul class="things" aria-label={t('things')}>
      {#each things as thing (thing.id)}
        <li class={{ locked: !thing.isOpen }}>
          {#if thing.toy}<Still toy={thing.toy} />{:else}<Still part={thing.part} skin={pet.skin} wear={thing.wear} />{/if}
          <span class="name">{local(thing.name)}</span>
          {#if thing.isOpen}
            <Button size="sm" disabled={Boolean(thing.toy) && !enabled('companion')} aria-label="{plain(thing.name)}: {thing.label}" onclick={thing.run}>{thing.label}</Button>
          {:else}
            <small>{t('from', { n: thing.at })}</small>
          {/if}
        </li>
      {/each}
    </ul>

    <div class="how">
      <h3>{t('how')}</h3>
      <p><Timer />{t('focus')}</p>
      <p><Droplet />{t('habits')}</p>
      <p>{t('feed')}</p>
    </div>
  {/if}
  {#if !on || earned.failed || known}
    <Field label={t('collect')} hint={t('collectHint')}><Toggle checked={on} label={t('collect')} onchange={(rewards) => patch({ companion: { rewards } })} /></Field>
  {/if}
</Section>

<style>
  .failed { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; }
  .total { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: 8px 14px; }
  .treat { position: relative; grid-row: span 2; width: 52px; height: 52px; }
  .sum { align-self: end; color: var(--muted); font-weight: 600; }
  strong { margin-right: 2px; color: var(--text); font: 700 30px/1.1 var(--font-display); font-variant-numeric: tabular-nums; }
  .bar { height: 8px; border-radius: 4px; background: var(--press); overflow: hidden; }
  .bar i { display: block; height: 100%; border-radius: inherit; background: var(--accent); transform-origin: 0 50%; transition: transform 0.5s var(--ease); }
  .next { grid-column: 2; color: var(--muted); font-size: 14px; }
  .things { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(108px, 50% - 4px), 1fr)); gap: 16px 8px; margin: 8px 0 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-rows: auto 1fr auto; justify-items: center; gap: 6px; min-width: 0; text-align: center; }
  .name { color: var(--text); font-size: 13px; font-weight: 600; }
  li small { display: grid; align-items: center; height: 28px; color: var(--muted); font-size: 13px; font-variant-numeric: tabular-nums; }
  .locked .name { color: var(--muted); }
  .locked > :global(.still) { filter: grayscale(1); opacity: 0.5; }
  .how { display: grid; gap: 6px; margin-top: 8px; }
  .how p { display: flex; gap: 10px; color: var(--muted); text-wrap: pretty; }
  .how p :global(svg) { flex: none; width: 17px; height: 17px; margin-top: 3px; color: var(--accent); }
  h3 { color: var(--text); font-size: 14px; font-weight: 650; }
</style>
