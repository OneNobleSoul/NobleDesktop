<script lang="ts">
  import Companion from '$lib/companion/Companion.svelte';
  import { Rewards as Earned } from '$lib/companion/rewards.svelte';
  import { skins, type Pose } from '$lib/companion/skins';
  import { Wardrobe } from '$lib/companion/wardrobe.svelte';
  import Field from '$lib/components/Field.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import type { DeepPartial } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import type { Companion as Settings, CompanionBehavior, Who } from '$lib/types';
  import WallpaperFill from '../../mini/WallpaperFill.svelte';
  import Choices from '../../parts/Choices.svelte';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';
  import StylePage from '../../parts/StylePage.svelte';
  import { openTab } from '../../parts/tabs';
  import Tabs from '../../parts/Tabs.svelte';
  import { percent } from '../../util/format';
  import Dressed from './Dressed.svelte';
  import Play from './Play.svelte';
  import Rewards from './Rewards.svelte';
  import WearSection from './WearSection.svelte';
  import Whereabouts from './Whereabouts.svelte';

  const t = translator({
    title: ['Begleiter', 'Companion'],
    lead: ['Läuft über deinen Desktop, sitzt auf Fenstern und erinnert dich an Pausen.', 'Walks across your desktop, sits on windows and reminds you of breaks.'],
    second: ['Zweites Tier', 'Second animal'],
    secondHint: ['Ein eigenes Tier mit eigenem Namen. Die beiden jagen sich, teilen sich den Ball und schlafen nebeneinander. Ein neuer Look ändert es nicht.', 'An animal of its own with its own name. The two chase each other, share the ball and sleep side by side. A new look does not change it.'],
    who: ['Welches Tier', 'Which animal'],
    animal: ['Tier', 'Animal'], cats: ['Katzen', 'Cats'], others: ['Andere Tiere', 'Other animals'],
    character: ['Charakter', 'Character'],
    name: ['Name', 'Name'], nameHint: ['So stellt sich dein Begleiter vor.', 'This is how your companion introduces itself.'],
    size: ['Größe', 'Size'],
    behavior: ['Verhalten', 'Behaviour'],
    roam: ['Streunt herum', 'Roams around'], roamText: ['Sucht sich selbst einen Platz auf Fenstern und am Dock.', 'Finds its own spots on windows and the dock.'],
    followMouse: ['Folgt der Maus', 'Follows the mouse'], followMouseText: ['Kommt dorthin, wo du gerade arbeitest.', 'Comes to where you are working.'],
    sleep: ['Schläft', 'Sleeps'], sleepText: ['Bleibt am Rand liegen und stört nie.', 'Stays at the edge and never disturbs you.'],
    stroke: ['{name} streicheln', 'Pet {name}'],
  });

  const a = $derived(app.settings.appearance);
  const second = $derived(app.settings.companion.second);
  const tabs = $derived<{ id: Who; label: string }[]>([{ id: 'first', label: a.companion.name }, ...(second.enabled ? [{ id: 'second' as const, label: second.look.name }] : [])]);
  /** The animal that is shown and changed here. */
  const who = $derived(openTab('companion', tabs));
  const c = $derived(who === 'second' ? second.look : a.companion);
  const set = (change: DeepPartial<Settings>) => void patch(who === 'second' ? { companion: { second: { look: change } } } : { appearance: { companion: change } });
  const groups = [
    { id: 'cats', list: skins.filter((s) => s.species === 'cat') },
    { id: 'others', list: skins.filter((s) => s.species !== 'cat') },
  ] as const;
  const behaviors: CompanionBehavior[] = ['roam', 'followMouse', 'sleep'];

  let stage = $state<HTMLElement>();
  let gaze = $state({ x: 0, y: 0 });
  let mood = $state<'happy' | 'sleep'>();
  let calm: ReturnType<typeof setTimeout> | undefined;
  const pose = $derived<Pose>(mood ?? (c.behavior === 'sleep' ? 'sleep' : 'sit'));
  const wardrobe = new Wardrobe(() => c.wear);
  const earned = new Earned();

  function look(e: PointerEvent): void {
    if (!stage) return;
    const box = stage.getBoundingClientRect();
    const limit = (v: number) => Math.round(Math.max(-1, Math.min(1, v)) * 20) / 20;
    const next = { x: limit((e.clientX - box.left - box.width / 2) / 320), y: limit((e.clientY - box.top - box.height * 0.6) / 260) };
    if (next.x !== gaze.x || next.y !== gaze.y) gaze = next;
  }
  function feel(next: 'happy' | 'sleep', ms: number): void {
    mood = next;
    clearTimeout(calm);
    calm = setTimeout(() => (mood = undefined), ms);
  }
  $effect(() => () => clearTimeout(calm));
</script>

<svelte:window onpointermove={look} />

<StylePage title={t('title')} lead={t('lead')} module="companion">
  {#snippet preview()}
    <button type="button" class="stage" bind:this={stage} aria-label={t('stroke', { name: c.name })} onclick={() => feel('happy', 1800)}>
      <WallpaperFill wallpaper={{ ...a.wallpaper, dim: 0, blur: 8 }} palette={a.palette} width={460} height={340} />
      <span class="pet" style:--s={0.62 + c.size * 0.38}><Dressed skin={c.skin} wear={wardrobe.wear} {pose} {gaze} bed={pose === 'sleep' ? c.bed : 'none'} size={190} animated /></span>
      <strong>{c.name}</strong>
    </button>
  {/snippet}

  <Section id="second">
    <Field label={t('second')} hint={t('secondHint')}><Toggle checked={second.enabled} label={t('second')} onchange={(enabled) => void patch({ companion: { second: { enabled } } })} /></Field>
  </Section>
  {#if second.enabled}<Tabs page="companion" label={t('who')} {tabs} current={who} />{/if}

  <Section title={t('animal')} id="animal">
    {#each groups as group (group.id)}
      <div class="skins" role="group" aria-label={t(group.id)}>
        {#each group.list as skin (skin.id)}
          <button type="button" aria-pressed={c.skin === skin.id} onclick={() => set({ skin: skin.id })}>
            <Companion skin={skin.id} size={76} animated={false} />
            {local(skin.name)}
          </button>
        {/each}
      </div>
    {/each}
  </Section>

  <!-- A new bed is tried at once. -->
  <WearSection pet={c} {set} isUnlocked={(id) => earned.isUnlocked(id)} byItself={wardrobe.byItself} onbed={() => feel('sleep', 4000)} />

  <Section title={t('character')} id="character">
    <div>
      <Field label={t('name')} hint={t('nameHint')}><TextField label={t('name')} value={c.name} maxlength={24} oninput={(e) => set({ name: e.currentTarget.value })} /></Field>
      <Field label={t('size')}><Range label={t('size')} value={c.size} min={0.5} max={2.5} step={0.05} format={percent} oninput={(size) => set({ size })} /></Field>
    </div>
    <Choices label={t('behavior')} value={c.behavior} options={behaviors.map((id) => ({ value: id, label: t(id), text: t(`${id}Text`) }))} onchange={(behavior) => set({ behavior })} />
  </Section>

  <Whereabouts />
  <Play {earned} />
  <Rewards {earned} pet={c} {set} />
</StylePage>

<style>
  .stage { position: relative; display: grid; place-items: end center; height: 320px; width: 100%; padding: 0 0 54px; border: 0; border-radius: var(--r-tile); background: var(--bg); overflow: hidden; box-shadow: 0 18px 44px rgb(0 0 0 / 0.28); }
  .pet { position: relative; transform: scale(var(--s)); transform-origin: 50% 100%; transition: transform 0.2s var(--ease); }
  .stage strong { position: absolute; bottom: 14px; padding: 4px 14px; border-radius: 14px; background: rgb(var(--bg-rgb) / 0.75); font: 650 16px/1.3 var(--font-display); }
  .skins { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(104px, 50% - 4px), 1fr)); gap: 8px; }
  .skins button { display: grid; justify-items: center; align-content: start; gap: 8px; padding: 12px 6px 10px; border: 0; border-radius: var(--r-tile); background: transparent; color: var(--muted); font-size: 13px; font-weight: 600; text-align: center; }
  .skins button:hover { background: var(--hover); color: var(--text); }
  .skins button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.2); color: var(--text); }
</style>
