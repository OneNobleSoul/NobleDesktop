<script lang="ts">
  // What the companion says and where it is. Every monitor has an overlay, one of them has the animal.
  // Behind the windows it is in a den instead, and the overlay only speaks for it. A second animal never speaks.
  import { untrack } from 'svelte';
  import { Wardrobe } from '$lib/companion/wardrobe.svelte';
  import { call, on } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { watchWorkArea } from '$lib/state/env.svelte';
  import { news } from '$lib/companion/wear/names';
  import type { CompanionPlace, Rect } from '$lib/types';
  import Bubble from './Bubble.svelte';
  import Carried from './Carried.svelte';
  import { animalsOn } from './homes';
  import Pets from './Pets.svelte';
  import { BASE_SIZE, bubbleSpot, moved, PAD, type Spot } from './place';
  import { freshMessages, lasting, Speeches } from './speech.svelte';

  interface Props {
    monitor: number;
    /** This is the den. */
    behind?: boolean;
  }
  let { monitor, behind = false }: Props = $props();

  let place = $state.raw<CompanionPlace>();
  /** Nobody comes in again because of an old arrival. The app keeps them as long. */
  const FRESH_MS = 8000;
  let since = 0;
  const wardrobes = { first: new Wardrobe(() => app.settings.appearance.companion.wear), second: new Wardrobe(() => app.settings.companion.second.look.wear) };
  const wear = $derived({ first: wardrobes.first.wear, second: wardrobes.second.wear });
  const looks = $derived({ first: app.settings.appearance.companion, second: app.settings.companion.second.look });
  /** Everybody on this monitor, in the overlay or in the den. */
  const here = $derived.by(() => {
    if (!enabled('companion') || !place) return [];
    const now = performance.now() - since < FRESH_MS ? place : { ...place, arrival: null, second: null };
    return animalsOn(monitor, now, app.settings, app.env.monitors.length, wear, untrack(() => width));
  });
  /** The one that speaks. */
  const near = $derived(here[0]?.who === 'first');
  const mine = $derived(app.settings.companion.behind === behind);
  const animals = $derived(mine ? here : []);
  const present = $derived(animals.length > 0);
  let paused = $state(false);
  const speeches = new Speeches();
  let body = $state.raw<Rect>();
  let touchable = $state.raw<Rect[]>([]);
  let menu = $state(false);
  let bubbleW = $state(0);
  let bubbleH = $state(0);
  let width = $state(innerWidth);
  let height = $state(innerHeight);
  const screen = $derived(app.env.monitors[monitor]);
  // The lower edge of the work area, so the dock and the taskbar stay below the paws.
  const FLOOR = 2;
  const ground = $derived((screen && screen.height > 0 ? (height * (screen.workY + screen.workHeight - screen.y)) / screen.height : height) - FLOOR);

  const speech = $derived(speeches.current && (near || speeches.current.kind === 'guard' || speeches.current.kind === 'reminder') ? speeches.current : undefined);
  /** Bubble and menu want the same place above the head. */
  const hidden = $derived(present && menu);
  /** Behind the windows it may sit right where the bubble appears. */
  const room = $derived(near && !mine ? BASE_SIZE * app.settings.appearance.companion.size : 0);
  const spot = $derived<Spot>(
    present && body ? bubbleSpot(body, bubbleW, bubbleH, width, height) : { x: width - bubbleW - 24, y: ground - room - bubbleH - 24, side: 'alone', tip: 0 },
  );
  /** Keeps the animal still while it speaks. */
  const attention = $derived(speeches.current ? { seconds: lasting(speeches.current) / 1000, startled: speeches.current.kind === 'guard' } : { seconds: 0, startled: false });

  watchWorkArea();

  $effect(() => on('companion:rests', (rests) => (paused = rests)));
  $effect(() => {
    const settle = (now: CompanionPlace) => {
      since = performance.now();
      place = now;
    };
    const off = on('companion:here', settle);
    void call('companion_place').then((now) => place ?? settle(now), (e: unknown) => console.error('companion_place', e));
    return off;
  });

  $effect(() => {
    if (!near || behind) return;
    const offs = [
      on('say', (s) => speeches.say({ kind: 'say', ...s })),
      on('rewards', ({ fresh }) => {
        for (const id of fresh) {
          const text = news(id, app.settings.appearance.companion.name);
          if (text) speeches.say({ kind: 'say', text, ms: 6000 });
        }
      }),
    ];
    let counts = call('messages_unread').catch(() => []);
    offs.push(
      on('messages:unread', async (list) => {
        const before = await counts;
        counts = Promise.resolve(list);
        for (const service of freshMessages(before, list)) speeches.say({ kind: 'unread', service });
      }),
    );
    return () => {
      for (const off of offs) off();
    };
  });

  // Warnings and reminders appear without the animal, too.
  $effect(() => {
    if (behind) return;
    const offs = [
      on('guard:warn', (w) => speeches.warn(w, Date.now())),
      on('guard:clear', () => speeches.clearGuard()),
      on('reminder:due', (r) => speeches.say({ kind: 'reminder', ...r })),
    ];
    return () => {
      for (const off of offs) off();
    };
  });

  $effect(() => {
    const current = speeches.current;
    const ms = current ? lasting(current) : Infinity;
    if (ms === Infinity || hidden) return;
    const timer = setTimeout(() => speeches.next(), ms);
    return () => clearTimeout(timer);
  });

  // Areas that accept the mouse. The first report also tells the app that speech bubbles can be shown now.
  let reported: Rect[] | undefined;
  $effect(() => {
    const regions = present ? [...touchable] : [];
    if (speech && !hidden && bubbleW > 0) regions.push({ x: spot.x, y: spot.y, w: bubbleW, h: bubbleH });
    if (reported && !moved(reported, regions, PAD)) return;
    reported = regions;
    void call('set_hit_regions', { regions }).catch((e: unknown) => console.error('set_hit_regions', e));
  });
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} oncontextmenu={(e) => e.preventDefault()} />

{#if present}
  <Pets {animals} {monitor} {paused} {width} {height} {ground} {attention} bind:body bind:menu bind:touchable />
{/if}
{#if enabled('companion') && !behind}<Carried {looks} {wear} here={here.map((a) => a.who)} />{/if}
{#if speech && !hidden}
  {#key speech}
    <Bubble {speech} {spot} bind:width={bubbleW} bind:height={bubbleH} onclose={() => speeches.next()} />
  {/key}
{/if}
