<script lang="ts">
  // The animal on this monitor: connects its brain with the screen. Events in, position and pose out.
  // Only there while the animal is, so every arrival starts with a fresh one.
  import { onMount, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import { Brain } from '$lib/companion/brain';
  import type { Side } from '$lib/companion/brain/mover';
  import Bed, { bedLift } from '$lib/companion/Bed.svelte';
  import Companion from '$lib/companion/Companion.svelte';
  import { Loop } from '$lib/companion/loop';
  import { buildFor } from '$lib/companion/rig/builds';
  import { skinDef, type Pose } from '$lib/companion/skins';
  import { Play } from '$lib/companion/toys/play';
  import { treatFor } from '$lib/companion/toys/treat';
  import { attempt } from '$lib/components/toast.svelte';
  import { call, on } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { Arrival, CompanionAct, Rect, Wear } from '$lib/types';
  import CompanionMenu from './CompanionMenu.svelte';
  import Floaters from './Floaters.svelte';
  import { bodyRect, BASE_SIZE, PAD, PAWS } from './place';
  import Toys from './Toys.svelte';
  import { across, route, screenAt, seenFrom } from './travel';

  interface Props {
    monitor: number;
    paused: boolean;
    wear: Wear;
    width: number;
    height: number;
    ground: number;
    attention: { seconds: number; startled: boolean };
    arrival: Arrival | null;
    body?: Rect;
    /** Its menu is open. */
    menu?: boolean;
    /** Areas that accept the mouse. */
    touchable: Rect[];
  }
  let { monitor, paused, wear, width, height, ground, attention, arrival, body = $bindable(), menu = $bindable(false), touchable = $bindable() }: Props = $props();
  const t = translator({ pet: ['{name} streicheln', 'Pet {name}'], screen: ['Bildschirm {n}', 'Screen {n}'] });

  /** While something is carried, the mouse belongs to this window on all monitors. */
  const EVERYWHERE: Rect = { x: -100_000, y: -100_000, w: 200_000, h: 200_000 };
  const look = $derived(app.settings.appearance.companion);
  const habits = $derived(app.settings.companion);
  const climbs = $derived(habits.climb && !habits.behind);
  const size = $derived(Math.round(BASE_SIZE * look.size));
  const screens = $derived(app.env.monitors);
  const others = $derived(screens.flatMap((s, i) => (i === monitor ? [] : [{ index: i, label: t('screen', { n: i + 1 }) + (s.name ? ` (${s.name})` : '') }])));

  const brain = new Brain(BASE_SIZE);
  const play = new Play(brain, () => buildFor(skinDef(look.skin)));
  let floaters = $state<Floaters>();
  let toys = $state<Toys>();
  let x = $state(0);
  let y = $state(0);
  let pose = $state<Pose>('sit');
  let facing = $state<Side>('left');
  let hunting = $state(false);
  let held = $state(false);
  let ballHeld = $state(false);
  let menuRect = $state.raw<Rect>();
  /** What the menu was opened on. */
  let clicked = $state.raw<Rect>();
  let ball = $state.raw<Rect>();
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
    const b = play.ball;
    ball = b ? { x: b.drawX - b.r, y: b.drawY - b.r, w: b.r * 2, h: b.r * 2 } : undefined;
    toys?.show(play.ball, play.treats);
  }
  const loop = new Loop((time) => {
    const moving = brain.moving || play.moving;
    // After a long pause the world continues, it does not catch up.
    const dt = Math.min(time, moving ? 0.05 : 0.6);
    play.step(dt);
    brain.tick(dt);
    if (held) carryOver();
    show();
    floatIn -= dt;
    if (floatIn < 0) {
      floatIn = 4 + Math.random() * 4;
      const side = facing === 'right' ? 1 : -1;
      if (pose === 'sleep') floaters?.rise('z', x + side * size * 0.3, y - lift - size * 0.36, size * 0.2);
      else if (brain.body.nod) floaters?.rise('note', x + side * size * 0.36, y - size * 0.8, size * 0.17);
    }
    if (brain.moving || play.moving || hunting) return 0;
    return pose === 'sleep' ? 400 : 100;
  });
  const heart = () => floaters?.rise('heart', x + (Math.random() - 0.5) * size * 0.5, y - size * 0.8, size * 0.19);
  brain.onheart = heart;
  play.onfed = heart;
  brain.errand = (dt) => play.steer(dt);

  $effect(() => {
    brain.setSize(size);
    loop.kick();
  });
  $effect(() => {
    brain.still = prefersReducedMotion.current;
  });
  $effect(() => {
    brain.behavior = look.behavior;
    loop.kick();
  });
  $effect(() => {
    // Window edges only arrive while it roams. Old ones would leave it standing in the air.
    if (look.behavior !== 'sleep' && climbs) return;
    brain.setPlatforms([]);
    if (untrack(() => paused)) brain.nap();
    untrack(show);
    loop.kick();
  });
  $effect(() => {
    brain.wakeful = habits.awake;
    loop.kick();
  });
  $effect(() => {
    brain.abroad = habits.everywhere && others.length > 0;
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
    loop.kick();
  });
  function settle(): void {
    brain.behavior = look.behavior;
    brain.still = prefersReducedMotion.current || paused;
    brain.setSize(size);
    brain.place(width, ground);
    if (arrival?.side === 'hand') brain.fallFrom(arrival.x ?? 0, arrival.y ?? 0, arrival.vx ?? 0, arrival.vy ?? 0);
    else if (arrival) brain.enter(arrival.side);
    brain.still = prefersReducedMotion.current;
  }
  $effect(() => {
    if (!paused) {
      loop.start();
      return () => loop.stop();
    }
    menu = false;
    // Nobody could take them away while it rests.
    ballHeld = false;
    play.clear();
    brain.nap();
    show();
  });
  $effect(() => {
    brain.listen(attention.seconds, attention.startled);
    loop.kick();
  });

  onMount(() => {
    const hour = () => brain.setHour(new Date().getHours());
    hour();
    const clock = setInterval(hour, 5 * 60_000);
    void call('focus_state').then((f) => brain.setFocus(f.phase), () => {});
    void call('media_state').then((m) => brain.setMusic(m.playing), () => {});
    const offs = [
      on('platforms', (list) => {
        if (!climbs) return;
        brain.setPlatforms(list);
        if (paused) brain.nap();
        show();
        loop.kick();
      }),
      on('pointer', (p) => {
        brain.setPointer(p.x, p.y, p.idleMs);
        leaveMenu(p.x, p.y);
        if (hunting) toys?.point(p.x, p.y);
      }),
      on('focus', (f) => brain.setFocus(f.phase)),
      on('media', (m) => brain.setMusic(m.available && m.playing)),
      on('companion:do', act),
      on('companion:call', ({ to }) => depart(to)),
    ];
    return () => {
      clearInterval(clock);
      clearTimeout(away);
      menu = false;
      for (const off of offs) off();
    };
  });

  // Other monitors --------------------------------------------------------------

  let goal: number | undefined;
  /** It goes because it was told to, not because it likes to. */
  let sent = false;
  function depart(to: number, told = true): void {
    if (to === monitor) {
      // Called back on the way out.
      goal = undefined;
      sent = false;
      brain.stay();
      loop.kick();
      return;
    }
    const [from, target] = [screens[monitor], screens[to]];
    if (!from || !target) return;
    goal = to;
    sent = told;
    // Nobody would see it walk.
    if (paused) void cross();
    else brain.leave(route(from, target).leave, told);
    loop.kick();
  }
  async function cross(): Promise<void> {
    const [from, target] = [screens[monitor], goal === undefined ? undefined : screens[goal]];
    const side = from && target ? route(from, target) : undefined;
    const gone = side && goal !== undefined && (await call('companion_go', { to: goal, arrival: { side: side.enter } }).catch(() => false));
    goal = undefined;
    if (gone || paused) return;
    brain.enter(side?.leave ?? 'right');
    loop.kick();
  }
  brain.onleft = () => void cross();
  brain.onnap = (on) => void call('companion_nap', { on }).catch(() => {});
  // A new one is awake, also after a nap in another window.
  brain.onnap(false);
  brain.onwander = () => {
    const pick = others[Math.floor(Math.random() * others.length)];
    if (pick) depart(pick.index, false);
  };

  // Hand --------------------------------------------------------------------------

  let shownOn: number | null = null;
  /** Shows the part of the animal that hangs over the border on the other monitor. */
  function carryOver(): void {
    const own = screens[monitor];
    const to = across(screens, monitor, { x: brain.drawX - size / 2, y: brain.drawY - size, w: size, h: size });
    if (shownOn !== null && shownOn !== to) void call('companion_carry', { to: shownOn, at: null }).catch(() => {});
    shownOn = to;
    const other = to === null ? undefined : screens[to];
    if (own && other && to !== null) void call('companion_carry', { to, at: seenFrom(other, own, { x: brain.drawX, y: brain.drawY }) }).catch(() => {});
  }
  async function letGo(): Promise<void> {
    const own = screens[monitor];
    const to = screenAt(screens, monitor, { x: brain.drawX, y: brain.drawY - size / 2 });
    const other = to === null || to === monitor ? undefined : screens[to];
    if (own && other && to !== null) {
      const arrival: Arrival = { side: 'hand', ...seenFrom(other, own, { x: brain.drawX, y: brain.drawY }), ...brain.swung };
      if (await call('companion_go', { to, arrival }).catch(() => false)) return;
    }
    if (shownOn !== null) void call('companion_carry', { to: shownOn, at: null }).catch(() => {});
    shownOn = null;
    if (sent && habits.monitor !== monitor) patch({ companion: { monitor } });
    goal = undefined;
    sent = false;
    brain.release();
    loop.kick();
  }

  let lastX = 0;
  let lastY = 0;
  let pressed = false;
  function press(e: PointerEvent): void {
    if (e.button !== 0) return;
    pressed = true;
    menu = false;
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
    void letGo();
  }
  function touch(action: () => void): void {
    action();
    loop.kick();
  }

  function pressBall(e: PointerEvent): void {
    if (e.button !== 0 || !play.ball) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    ballHeld = true;
    brain.wakeUp();
    play.excite();
    touch(() => play.ball?.grab(e.clientX, e.clientY));
  }
  function moveBall(e: PointerEvent): void {
    if (ballHeld) touch(() => play.ball?.drag(e.clientX, e.clientY));
  }
  function releaseBall(): void {
    if (!ballHeld) return;
    ballHeld = false;
    play.excite();
    touch(() => play.ball?.release());
  }

  // Menu and games ----------------------------------------------------------------

  function toggleMenu(e: MouseEvent, on: Rect | undefined): void {
    e.preventDefault();
    clicked = on;
    menu = !menu;
    loop.kick();
  }
  const HUNT_SECONDS = 30;
  function act(what: CompanionAct): void {
    menu = false;
    if (paused) return;
    if (what === 'putAway') {
      ballHeld = false;
      touch(() => play.putAway());
      show();
      return;
    }
    if (!sent) brain.stay();
    // Without motion nothing can be hunted, but it is glad about it.
    if (prefersReducedMotion.current && what !== 'nap') brain.pet(60);
    else if (what === 'laser') brain.hunt(brain.hunting ? 0 : HUNT_SECONDS);
    else if (what === 'nap') {
      if (brain.pose === 'sleep') brain.wakeUp();
      else brain.doze();
    } else {
      brain.wakeUp();
      if (what === 'ball') play.throwBall();
      else play.drop(treatFor(skinDef(look.skin).species));
    }
    show();
    loop.kick();
  }
  function send(to: number): void {
    menu = false;
    patch({ companion: { monitor: to } });
    // At home there already, but it has been somewhere else.
    if (habits.monitor === to) depart(to);
  }

  $effect(() => {
    brain.waiting = menu;
  });
  /** Behind the windows its menu could not be read, and it would vanish from the hand. */
  const front = $derived(habits.behind && (menu || held));
  $effect(() => {
    if (!front) return;
    const bring = (on: boolean) => void call('companion_front', { on }).catch(() => {});
    bring(true);
    return () => bring(false);
  });
  /** The window never hears a click beside the menu, so it closes once the mouse has gone away. */
  const MENU_MS = 900;
  const MENU_PX = 50;
  let away: ReturnType<typeof setTimeout> | undefined;
  function leaveMenu(px: number, py: number): void {
    const near = [area, ball, menuRect].some((r) => r && px > r.x - MENU_PX && py > r.y - MENU_PX && px < r.x + r.w + MENU_PX && py < r.y + r.h + MENU_PX);
    if (!menu || near) {
      clearTimeout(away);
      away = undefined;
    } else away ??= setTimeout(() => (menu = false), MENU_MS);
  }

  // Areas that accept the mouse ------------------------------------------------

  $effect(() => {
    body = area;
  });
  $effect(() => {
    if (held || ballHeld) touchable = [EVERYWHERE];
    else if (paused) touchable = [];
    else {
      const list = [area, ...(ball ? [ball] : [])].map((r) => ({ x: r.x - PAD, y: r.y - PAD, w: r.w + 2 * PAD, h: r.h + 2 * PAD }));
      touchable = menu && menuRect ? [...list, menuRect] : list;
    }
  });
</script>

{#if bed}
  <div class="bed" style:width="{size}px" style:height="{size}px" style:transform="translate({x - size / 2}px, {y - size * PAWS}px)"><Bed kind={bed} {size} layer="back" /></div>
{/if}
<div class="animal" style:width="{size}px" style:height="{size}px" style:transform="translate({x - size / 2}px, {y - lift - size * PAWS}px)">
  <Companion skin={look.skin} {wear} {pose} {facing} {size} gaze={brain.gaze} body={brain.body} animated={!paused} />
</div>
{#if bed}
  <div class="bed" style:width="{size}px" style:height="{size}px" style:transform="translate({x - size / 2}px, {y - size * PAWS}px)"><Bed kind={bed} {size} layer="front" /></div>
{/if}
<Toys bind:this={toys} {size} laser={hunting && !paused} />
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
  oncontextmenu={(e) => toggleMenu(e, area)}
></button>
{#if ball}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class={['touch', { held: ballHeld }]}
    style:width="{ball.w}px"
    style:height="{ball.h}px"
    style:transform="translate({ball.x}px, {ball.y}px)"
    onpointerdown={pressBall}
    onpointermove={moveBall}
    onpointerup={releaseBall}
    onpointercancel={releaseBall}
    oncontextmenu={(e) => toggleMenu(e, ball)}
  ></div>
{/if}
<Floaters bind:this={floaters} />
{#if menu}
  <CompanionMenu
    at={clicked ?? area}
    {width}
    {height}
    name={look.name}
    asleep={pose === 'sleep'}
    ball={ball !== undefined}
    laser={hunting}
    monitors={others}
    onact={act}
    onsend={send}
    onsettings={() => {
      menu = false;
      void attempt(() => call('open_hub', { page: 'companion' }));
    }}
    bind:rect={menuRect}
  />
{/if}

<style>
  .animal, .bed { position: absolute; left: 0; top: 0; }
  .animal { will-change: transform; }
  .animal :global(svg), .bed :global(svg) { display: block; }
  .touch { position: absolute; left: 0; top: 0; padding: 0; border: 0; border-radius: 40%; background: none; pointer-events: auto; cursor: grab; touch-action: none; }
  .held { cursor: grabbing; }
</style>
