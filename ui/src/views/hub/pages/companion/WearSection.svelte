<script lang="ts">
  // Clothes, glasses and the bed, each shown on the chosen animal.
  import { buildFor } from '$lib/companion/rig/builds';
  import { poseRig } from '$lib/companion/rig/poses';
  import { skinDef } from '$lib/companion/skins';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { BEDS, FACE_WEAR, HEAD_WEAR, NECK_WEAR, type Companion, type CompanionBed, type FaceWear, type HeadWear, type LocalText, type NeckWear, type Wear } from '$lib/types';
  import Section from '../../parts/Section.svelte';
  import Dressed from './Dressed.svelte';

  interface Props {
    /** What it has put on its head without being told. */
    byItself?: HeadWear;
    onbed: () => void;
  }
  let { byItself, onbed }: Props = $props();

  const t = translator({
    title: ['Anziehen', 'Dressing up'], hint: ['Stoffe nehmen die Akzentfarbe deines Looks an.', 'Cloth takes on the accent colour of your look.'],
    head: ['Kopf', 'Head'], face: ['Gesicht', 'Face'], neck: ['Hals', 'Neck'], bed: ['Schlafplatz', 'Bed'],
    holiday: ['Von selbst aufgesetzt: {hat}, wegen der Feiertage.', 'Put on by itself: {hat}, for the holidays.'],
    playing: ['Von selbst aufgesetzt: {hat}, weil ein Spiel läuft.', 'Put on by itself: {hat}, because a game is running.'],
    never: ['Abschalten', 'Switch off'],
    seasonal: ['Passt sich an Feiertage an', 'Dresses up for holidays'],
    seasonalHint: [
      'Solange der Kopf frei ist: Hexenhut vom 25. bis 31. Oktober, Weihnachtsmütze vom 1. bis 26. Dezember, Partyhut an Silvester und Neujahr.',
      'While nothing is on its head: a witch hat from 25 to 31 October, a Santa hat from 1 to 26 December, a party hat on New Year’s Eve and New Year’s Day.',
    ],
  });
  // Long names may break at \u00AD where the pictures are narrow.
  const nothing: LocalText = { de: 'Nichts', en: 'Nothing' };
  const heads: Record<HeadWear, LocalText> = {
    none: nothing, party: { de: 'Partyhut', en: 'Party hat' }, santa: { de: 'Weihnachts\u00ADmütze', en: 'Santa hat' }, witch: { de: 'Hexenhut', en: 'Witch hat' },
    crown: { de: 'Krone', en: 'Crown' }, topHat: { de: 'Zylinder', en: 'Top hat' }, beanie: { de: 'Strick\u00ADmütze', en: 'Beanie' }, flower: { de: 'Blume', en: 'Flower' }, headset: 'Headset',
  };
  const faces: Record<FaceWear, LocalText> = {
    none: nothing, glasses: { de: 'Brille', en: 'Glasses' }, sunglasses: { de: 'Sonnen\u00ADbrille', en: 'Sunglasses' }, hearts: { de: 'Herzbrille', en: 'Heart glasses' }, monocle: { de: 'Monokel', en: 'Monocle' },
  };
  const necks: Record<NeckWear, LocalText> = {
    none: nothing, collar: { de: 'Halsband', en: 'Collar' }, bow: { de: 'Schleife', en: 'Bow' }, scarf: { de: 'Schal', en: 'Scarf' }, bandana: { de: 'Halstuch', en: 'Bandana' },
  };
  const beds: Record<CompanionBed, LocalText> = { none: nothing, cushion: { de: 'Kissen', en: 'Cushion' }, basket: { de: 'Korb', en: 'Basket' }, box: { de: 'Karton', en: 'Box' } };

  const c = $derived(app.settings.appearance.companion);
  const set = (companion: Partial<Omit<Companion, 'wear'>> & { wear?: Partial<Wear> }) => patch({ appearance: { companion } });
  const stop = () => patch(byItself === 'headset' ? { games: { headset: false } } : { companion: { seasonal: false } });
  interface Option { id: string; name: LocalText; on: boolean; wear: Wear; bed?: CompanionBed; choose: () => void }
  const rows = $derived<{ id: 'head' | 'face' | 'neck' | 'bed'; options: Option[] }[]>([
    { id: 'head', options: HEAD_WEAR.map((head) => ({ id: head, name: heads[head], on: c.wear.head === head, wear: { ...c.wear, head }, choose: () => set({ wear: { head } }) })) },
    { id: 'face', options: FACE_WEAR.map((face) => ({ id: face, name: faces[face], on: c.wear.face === face, wear: { ...c.wear, face }, choose: () => set({ wear: { face } }) })) },
    { id: 'neck', options: NECK_WEAR.map((neck) => ({ id: neck, name: necks[neck], on: c.wear.neck === neck, wear: { ...c.wear, neck }, choose: () => set({ wear: { neck } }) })) },
    {
      id: 'bed',
      options: BEDS.map((bed) => ({
        id: bed, name: beds[bed], on: c.bed === bed, wear: c.wear, bed,
        choose: () => {
          set({ bed });
          onbed();
        },
      })),
    },
  ]);

  // Clothes are small, so their pictures only show the part of the animal that wears them.
  const BOX = 84;
  const sit = $derived(poseRig('sit', buildFor(skinDef(c.skin))));
  /** Size of the animal and the point in the middle of the picture, in its own units. */
  const views = $derived({
    head: { size: 148, x: sit.headX, y: sit.headY - 14 }, face: { size: 148, x: sit.headX, y: sit.headY - 5 }, neck: { size: 126, x: sit.headX, y: sit.headY + 17 },
    bed: { size: 72, x: 0, y: -42 },
    // Wider than the head.
    headset: { size: 112, x: sit.headX, y: sit.headY - 4 },
  });
</script>

<Section title={t('title')} hint={t('hint')} id="wear">
  {#each rows as row (row.id)}
    <div class="row">
      <h3>{t(row.id)}</h3>
      <div class={['options', { wide: row.id === 'bed' }]} role="group" aria-label={t(row.id)}>
        {#each row.options as o (o.id)}
          {const view = $derived(views[o.id === 'headset' ? 'headset' : row.id])}
          <button type="button" aria-pressed={o.on} onclick={o.choose}>
            <span class="still" aria-hidden="true" style:max-width="{BOX}px" style:height="{BOX}px">
              <span style:left="calc(50% - {((view.x + 100) * view.size) / 200}px)" style:top="{BOX / 2 - ((view.y + 188) * view.size) / 200}px">
                <Dressed skin={c.skin} wear={o.wear} bed={o.bed} pose={o.bed ? 'sleep' : 'sit'} size={view.size} />
              </span>
            </span>
            {local(o.name)}
          </button>
        {/each}
      </div>
      {#if row.id === 'head' && byItself}
        <p>
          {t(byItself === 'headset' ? 'playing' : 'holiday', { hat: local(heads[byItself]) })}
          <Button size="sm" onclick={stop}>{t('never')}</Button>
        </p>
      {/if}
    </div>
  {/each}
  <Field label={t('seasonal')} hint={t('seasonalHint')}><Toggle checked={app.settings.companion.seasonal} label={t('seasonal')} onchange={(seasonal) => patch({ companion: { seasonal } })} /></Field>
</Section>

<style>
  .row { display: grid; gap: 6px; }
  h3 { color: var(--muted); font-size: 13px; font-weight: 650; }
  p { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin: 4px 0 6px; font-size: 14px; }
  /* Five in a row wherever they fit, so no single picture is left over. */
  .options { display: grid; grid-template-columns: repeat(auto-fill, minmax(clamp(var(--least, 66px), (100% - 33px) / 5, 104px), 1fr)); gap: 8px; }
  .wide { --least: min(84px, 50% - 4px); }
  button { display: grid; justify-items: center; align-content: start; gap: 6px; min-width: 0; padding: 8px 2px 10px; border: 0; border-radius: var(--r-tile); background: transparent; color: var(--muted); font-size: 13px; font-weight: 600; text-align: center; }
  button:hover { background: var(--hover); color: var(--text); }
  button[aria-pressed='true'] { background: rgb(var(--accent-rgb) / 0.2); color: var(--text); }
  .still { position: relative; display: block; width: 100%; overflow: hidden; border-radius: 12px; background: rgb(var(--text-rgb) / 0.06); }
  .still > span { position: absolute; }
</style>
