<script lang="ts">
  // Connects the brain of the companion with the screen: events in, position and pose out.
  import { prefersReducedMotion } from 'svelte/motion';
  import { Brain } from '$lib/companion/brain';
  import Companion from '$lib/companion/Companion.svelte';
  import { Loop } from '$lib/companion/loop';
  import type { Pose } from '$lib/companion/skins';
  import { attempt } from '$lib/components/toast.svelte';
  import { call, on } from '$lib/ipc';
  import { app, enabled } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { MonitorInfo, Rect } from '$lib/types';
  import Bubble from './Bubble.svelte';
  import Floaters from './Floaters.svelte';
  import { bodyRect, bubbleSpot, moved, PAWS, type Spot } from './place';
  import { freshMessages, lasting, Speeches } from './speech.svelte';

  interface Props { paused: boolean }
  let { paused }: Props = $props();
  const t = translator({ pet: ['{name} streicheln', 'Pet {name}'] });

  const BASE_SIZE = 96;
  const PAD = 6;
  const look = $derived(app.settings.appearance.companion);
  const size = $derived(Math.round(BASE_SIZE * look.size));
  const present = $derived(enabled('companion'));
  const awake = $derived(present && !paused);

  const brain = new Brain(BASE_SIZE);
  const speeches = new Speeches();
  let floaters = $state<Floaters>();
  let x = $state(0);
  let y = $state(0);
  let pose = $state<Pose>('sit');
  let facing = $state<'left' | 'right'>('left');
  let held = $state(false);
  let bubbleW = $state(0);
  let bubbleH = $state(0);
  let width = $state(innerWidth);
  let height = $state(innerHeight);
  let monitor = $state.raw<MonitorInfo | undefined>(app.env.monitors[0]);
  // The lower edge of the work area, so the dock and the taskbar stay below the paws.
  const FLOOR = 2;
  const ground = $derived((monitor && monitor.height > 0 ? (height * (monitor.workY + monitor.workHeight - monitor.y)) / monitor.height : height) - FLOOR);

  const body = $derived(bodyRect(pose, facing === 'right', x, y, size));
  const speech = $derived(speeches.current && (present || speeches.current.kind === 'guard' || speeches.current.kind === 'reminder') ? speeches.current : undefined);
  const spot = $derived<Spot>(
    present ? bubbleSpot(body, bubbleW, bubbleH, width, height) : { x: width - bubbleW - 24, y: ground - bubbleH - 24, side: 'alone', tip: 0 },
  );

  // Movement -------------------------------------------------------------------

  let floatIn = 3;
  function show(): void {
    x = brain.drawX;
    y = brain.drawY;
    pose = brain.pose;
    facing = brain.facing;
  }
  const loop = new Loop((dt) => {
    // After a long pause the world continues, it does not catch up.
    brain.tick(Math.min(dt, brain.moving ? 0.05 : 0.6));
    show();
    floatIn -= dt;
    if (floatIn < 0) {
      floatIn = 4 + Math.random() * 4;
      const side = facing === 'right' ? 1 : -1;
      if (pose === 'sleep') floaters?.rise('z', x + side * size * 0.3, y - size * 0.36, size * 0.2);
      else if (brain.body.nod) floaters?.rise('note', x + side * size * 0.36, y - size * 0.8, size * 0.17);
    }
    if (brain.moving) return 0;
    return pose === 'sleep' ? 400 : 100;
  });
  brain.onheart = () => floaters?.rise('heart', x + (Math.random() - 0.5) * size * 0.5, y - size * 0.8, size * 0.19);

  $effect(() => {
    brain.setSize(size);
    loop.kick();
  });
  $effect(() => {
    brain.still = prefersReducedMotion.current;
  });
  $effect(() => {
    if (brain.behavior === look.behavior) return;
    brain.behavior = look.behavior;
    // Window edges only arrive while it roams. Old ones would leave it standing in the air.
    if (look.behavior !== 'roam') brain.setPlatforms([]);
    loop.kick();
  });
  let placed = false;
  $effect(() => {
    if (placed) brain.setWorld(width, ground);
    else {
      brain.behavior = look.behavior;
      brain.place(width, ground);
      placed = true;
    }
    show();
    loop.kick();
  });
  $effect(() => {
    if (!present) return;
    if (awake) {
      loop.start();
      return () => loop.stop();
    }
    brain.nap();
    show();
  });

  // Events ---------------------------------------------------------------------

  $effect(() => {
    if (!present) return;
    const hour = () => brain.setHour(new Date().getHours());
    hour();
    const clock = setInterval(hour, 5 * 60_000);
    void call('focus_state').then((f) => brain.setFocus(f.phase), () => {});
    void call('media_state').then((m) => brain.setMusic(m.playing), () => {});
    const offs = [
      on('platforms', (list) => {
        brain.setPlatforms(list);
        if (paused) brain.nap();
        show();
        loop.kick();
      }),
      on('pointer', (p) => brain.setPointer(p.x, p.y, p.idleMs)),
      on('focus', (f) => brain.setFocus(f.phase)),
      on('media', (m) => brain.setMusic(m.available && m.playing)),
      on('say', (s) => speeches.say({ kind: 'say', ...s })),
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
      clearInterval(clock);
      for (const off of offs) off();
    };
  });

  // Warnings and reminders appear without the animal, too.
  $effect(() => {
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
    if (!current) return brain.listen(0);
    const ms = lasting(current);
    brain.listen(ms / 1000, current.kind === 'guard');
    loop.kick();
    if (ms < Infinity) {
      const timer = setTimeout(() => speeches.next(), ms);
      return () => clearTimeout(timer);
    }
  });

  // The dock reserves its edge a moment after it changed.
  $effect(() => {
    void [width, height, enabled('dock'), app.settings.dock.autohide, app.settings.dock.hideTaskbar, app.settings.appearance.dock.edge, app.settings.appearance.dock.iconSize];
    const timer = setTimeout(() => void call('get_env').then((env) => (monitor = env.monitors[0] ?? monitor), () => {}), 1200);
    return () => clearTimeout(timer);
  });

  // Areas that accept the mouse ------------------------------------------------

  let reported: Rect[] = [];
  $effect(() => {
    const regions: Rect[] = [];
    if (held) regions.push({ x: 0, y: 0, w: width, h: height });
    else {
      if (awake) regions.push({ x: body.x - PAD, y: body.y - PAD, w: body.w + 2 * PAD, h: body.h + 2 * PAD });
      if (speech && bubbleW > 0) regions.push({ x: spot.x, y: spot.y, w: bubbleW, h: bubbleH });
    }
    if (!moved(reported, regions, PAD)) return;
    reported = regions;
    void call('set_hit_regions', { regions }).catch((e: unknown) => console.error('set_hit_regions', e));
  });

  let lastX = 0;
  let lastY = 0;
  let pressed = false;
  function press(e: PointerEvent): void {
    if (e.button !== 0) return;
    pressed = true;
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
    loop.kick();
  }
  function release(): void {
    pressed = false;
    if (!held) return;
    held = false;
    brain.release();
    loop.kick();
  }
  function touch(action: () => void): void {
    action();
    loop.kick();
  }
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

{#if present}
  <div class="animal" style:width="{size}px" style:height="{size}px" style:transform="translate({x - size / 2}px, {y - size * PAWS}px)">
    <Companion skin={look.skin} {pose} {facing} {size} gaze={brain.gaze} body={brain.body} animated={awake} />
  </div>
  <button
    class={['touch', { held }]}
    aria-label={t('pet', { name: look.name })}
    disabled={paused}
    style:width="{body.w}px"
    style:height="{body.h}px"
    style:transform="translate({body.x}px, {body.y}px)"
    onpointerdown={press}
    onpointermove={move}
    onpointerup={release}
    onpointercancel={release}
    onclick={(e) => touch(() => brain.pet(e.detail === 0 ? 60 : 25))}
    ondblclick={() => touch(() => brain.jumpForJoy())}
    oncontextmenu={(e) => {
      e.preventDefault();
      void attempt(() => call('open_hub', { page: 'companion' }));
    }}
  ></button>
{/if}
<Floaters bind:this={floaters} />
{#if speech}
  {#key speech}
    <Bubble {speech} {spot} bind:width={bubbleW} bind:height={bubbleH} onclose={() => speeches.next()} />
  {/key}
{/if}

<style>
  .animal { position: absolute; left: 0; top: 0; will-change: transform; }
  .animal :global(svg) { display: block; }
  .touch { position: absolute; left: 0; top: 0; padding: 0; border: 0; border-radius: 40%; background: none; pointer-events: auto; cursor: grab; touch-action: none; }
  .held { cursor: grabbing; }
</style>
