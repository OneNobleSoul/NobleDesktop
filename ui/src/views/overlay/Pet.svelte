<script module lang="ts">
  /** An animal as its window sees it. */
  export interface Member {
    readonly who: Who;
    readonly look: Animal['look'];
    /** See `Animal.follows`. */
    readonly follows: boolean;
    readonly brain: Brain;
    readonly play: Play;
    /** Where it can be touched. */
    readonly area: Rect;
    readonly held: boolean;
    readonly asleep: boolean;
    readonly hunting: boolean;
    step(dt: number): void;
    /** Draws it where its brain is. */
    show(): void;
  }
  /** What all animals of a window share, see Pets.svelte. */
  export interface Crew {
    readonly box: Toybox;
    /** It is part of the window until the returned function is called. */
    join(member: Member): () => void;
    /** Something has changed, so the next frame must not wait. */
    kick(): void;
    openMenu(member: Member, e: MouseEvent): void;
    closeMenu(): void;
    /** The user has put it down on this monitor. */
    stays(member: Member): void;
  }
</script>

<script lang="ts">
  // One animal: connects its brain with the screen and with the hand of the user.
  // Only there while the animal is, so every arrival starts with a fresh one.
  import { untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { Brain } from '$lib/companion/brain';
  import type { Side } from '$lib/companion/brain/mover';
  import Bed, { bedLift } from '$lib/companion/Bed.svelte';
  import Companion from '$lib/companion/Companion.svelte';
  import { buildFor } from '$lib/companion/rig/builds';
  import { skinDef, type Pose } from '$lib/companion/skins';
  import { Play } from '$lib/companion/toys/play';
  import type { Toybox } from '$lib/companion/toys/toybox';
  import { call } from '$lib/ipc';
  import { app } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Arrival, Rect, Who } from '$lib/types';
  import Floaters from './Floaters.svelte';
  import type { Animal } from './homes';
  import { BEHIND } from './journey';
  import { bodyRect, BASE_SIZE, PAWS } from './place';
  import { across, screenAt, seenFrom } from './travel';

  interface Props {
    animal: Animal;
    crew: Crew;
    monitor: number;
    paused: boolean;
    width: number;
    ground: number;
  }
  let { animal, crew, monitor, paused, width, ground }: Props = $props();
  const t = translator({ pet: ['{name} streicheln', 'Pet {name}'] });

  const look = $derived(animal.look);
  const size = $derived(Math.round(BASE_SIZE * look.size));
  const screens = $derived(app.env.monitors);

  const brain = new Brain(BASE_SIZE);
  const play = new Play(brain, () => buildFor(skinDef(look.skin)), untrack(() => crew.box));
  let floaters = $state<Floaters>();
  let x = $state(0);
  let y = $state(0);
  let pose = $state<Pose>('sit');
  let facing = $state<Side>('left');
  let hunting = $state(false);
  let held = $state(false);
  const bed = $derived(pose === 'sleep' && look.bed !== 'none' ? look.bed : undefined);
  const lift = $derived(bed ? (bedLift(bed) / 200) * size : 0);
  const area = $derived(bodyRect(pose, facing === 'right', x, y - lift, size));

  // Movement -------------------------------------------------------------------

  let floatIn = 3;
  function show(): void {
    x = brain.drawX;
    y = brain.drawY;
    pose = brain.pose;
    facing = brain.facing;
    hunting = brain.hunting;
  }
  const me: Member = {
    get who() { return animal.who; },
    get look() { return look; },
    get follows() { return animal.follows; },
    brain,
    play,
    get area() { return area; },
    get held() { return held; },
    get asleep() { return pose === 'sleep'; },
    get hunting() { return hunting; },
    step(dt) {
      brain.tick(dt);
      if (held) carryOver();
      show();
      floatIn -= dt;
      if (floatIn >= 0) return;
      floatIn = 4 + Math.random() * 4;
      const side = facing === 'right' ? 1 : -1;
      if (pose === 'sleep') floaters?.rise('z', x + side * size * 0.3, y - lift - size * 0.36, size * 0.2);
      else if (brain.body.nod) floaters?.rise('note', x + side * size * 0.36, y - size * 0.8, size * 0.17);
    },
    show,
  };
  const heart = () => floaters?.rise('heart', x + (Math.random() - 0.5) * size * 0.5, y - size * 0.8, size * 0.19);
  brain.onheart = heart;
  play.onfed = heart;

  $effect(() => {
    brain.setSize(size);
    crew.kick();
  });
  $effect(() => {
    brain.still = prefersReducedMotion.current;
  });
  $effect(() => {
    brain.behavior = look.behavior;
    crew.kick();
  });
  let placed = false;
  $effect(() => {
    // Read before the branch, or the first run would not depend on them.
    const [w, floor] = [width, ground];
    if (placed) brain.setWorld(w, floor);
    else {
      placed = true;
      untrack(settle);
    }
    show();
    crew.kick();
  });
  function settle(): void {
    const { arrival } = animal;
    brain.behavior = look.behavior;
    brain.still = prefersReducedMotion.current || paused;
    brain.setSize(size);
    brain.place(width, ground);
    if (arrival?.side === 'hand') brain.fallFrom(arrival.x ?? 0, arrival.y ?? 0, arrival.vx ?? 0, arrival.vy ?? 0);
    else if (arrival) brain.enter(arrival.side, animal.behind ? size * BEHIND : 0);
    brain.still = prefersReducedMotion.current;
  }
  $effect(() => untrack(() => crew.join(me)));
  $effect(() => {
    if (!paused) return;
    brain.nap();
    show();
  });

  // Hand --------------------------------------------------------------------------

  let shownOn: number | null = null;
  /** Shows the part of the animal that hangs over the border on the other monitor. */
  function carryOver(): void {
    const own = screens[monitor];
    const to = across(screens, monitor, { x: brain.drawX - size / 2, y: brain.drawY - size, w: size, h: size });
    if (shownOn !== null && shownOn !== to) void call('companion_carry', { to: shownOn, at: null }).catch(() => {});
    shownOn = to;
    const other = to === null ? undefined : screens[to];
    if (own && other && to !== null) void call('companion_carry', { to, at: { ...seenFrom(other, own, { x: brain.drawX, y: brain.drawY }), who: animal.who } }).catch(() => {});
  }
  async function letGo(): Promise<void> {
    const own = screens[monitor];
    const to = screenAt(screens, monitor, { x: brain.drawX, y: brain.drawY - size / 2 });
    const other = to === null || to === monitor ? undefined : screens[to];
    if (own && other && to !== null) {
      const arrival: Arrival = { side: 'hand', who: animal.who, ...seenFrom(other, own, { x: brain.drawX, y: brain.drawY }), ...brain.swung };
      if (await call('companion_go', { to, arrival }).catch(() => false)) return;
    }
    if (shownOn !== null) void call('companion_carry', { to: shownOn, at: null }).catch(() => {});
    shownOn = null;
    crew.stays(me);
    brain.release();
    crew.kick();
  }

  let lastX = 0;
  let lastY = 0;
  let pressed = false;
  function press(e: PointerEvent): void {
    if (e.button !== 0) return;
    pressed = true;
    crew.closeMenu();
    [lastX, lastY] = [e.clientX, e.clientY];
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent): void {
    const distance = Math.hypot(e.clientX - lastX, e.clientY - lastY);
    if (held) brain.drag(e.clientX, e.clientY);
    else if (!pressed) brain.pet(Math.min(distance, 30));
    else if (distance > 5) {
      held = true;
      brain.grab(e.clientX, e.clientY);
    } else return;
    [lastX, lastY] = [e.clientX, e.clientY];
    show();
    crew.kick();
  }
  function release(): void {
    pressed = false;
    if (!held) return;
    held = false;
    void letGo();
  }
  function touch(action: () => void): void {
    action();
    crew.kick();
  }
</script>

{#if bed}
  <div class="bed" style:width="{size}px" style:height="{size}px" style:transform="translate({x - size / 2}px, {y - size * PAWS}px)"><Bed kind={bed} {size} layer="back" /></div>
{/if}
<div class={['animal', { held }]} style:width="{size}px" style:height="{size}px" style:transform="translate({x - size / 2}px, {y - lift - size * PAWS}px)">
  <Companion skin={look.skin} wear={animal.wear} {pose} {facing} {size} gaze={brain.gaze} body={brain.body} animated={!paused} />
</div>
{#if bed}
  <div class="bed" style:width="{size}px" style:height="{size}px" style:transform="translate({x - size / 2}px, {y - size * PAWS}px)"><Bed kind={bed} {size} layer="front" /></div>
{/if}
<button
  class={['touch', { held }]}
  aria-label={t('pet', { name: look.name })}
  disabled={paused}
  style:width="{area.w}px"
  style:height="{area.h}px"
  style:transform="translate({area.x}px, {area.y}px)"
  onpointerdown={press}
  onpointermove={move}
  onpointerup={release}
  onpointercancel={release}
  onclick={(e) => touch(() => brain.pet(e.detail === 0 ? 60 : 25))}
  ondblclick={() => touch(() => brain.jumpForJoy())}
  oncontextmenu={(e) => crew.openMenu(me, e)}
></button>
<Floaters bind:this={floaters} />

<style>
  .animal, .bed { position: absolute; left: 0; top: 0; }
  .animal { will-change: transform; }
  .animal :global(svg), .bed :global(svg) { display: block; }
  .touch { position: absolute; left: 0; top: 0; padding: 0; border: 0; border-radius: 40%; background: none; pointer-events: auto; cursor: grab; touch-action: none; }
  /* In front of the other animal. */
  .held { z-index: 1; cursor: grabbing; }
</style>
