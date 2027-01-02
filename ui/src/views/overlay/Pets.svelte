<script lang="ts">
  // The animals of one window: one clock for all of them, what happens around them, their toys, their menu and
  // the way to another monitor.
  import { onMount, untrack } from 'svelte';
  import { prefersReducedMotion } from 'svelte/motion';
  import type { Brain } from '$lib/companion/brain';
  import { Company } from '$lib/companion/brain/company';
  import { Loop } from '$lib/companion/loop';
  import { skinDef } from '$lib/companion/skins';
  import { Toybox } from '$lib/companion/toys/toybox';
  import { treatFor } from '$lib/companion/toys/treat';
  import { attempt } from '$lib/components/toast.svelte';
  import { call, on } from '$lib/ipc';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { CompanionAct, FocusPhase, Platform, Rect, Who } from '$lib/types';
  import CompanionMenu from './CompanionMenu.svelte';
  import type { Animal } from './homes';
  import { Journey } from './journey';
  import Pet, { type Crew, type Member } from './Pet.svelte';
  import { BASE_SIZE, PAD } from './place';
  import Toys from './Toys.svelte';
  import { route } from './travel';

  interface Props {
    animals: readonly Animal[];
    monitor: number;
    paused: boolean;
    width: number;
    height: number;
    ground: number;
    /** For the animal that speaks. */
    attention: { seconds: number; startled: boolean };
    /** Where the one that speaks is. */
    body?: Rect;
    /** A menu is open. */
    menu?: boolean;
    /** Areas that accept the mouse. */
    touchable: Rect[];
  }
  let { animals, monitor, paused, width, height, ground, attention, body = $bindable(), menu = $bindable(false), touchable = $bindable() }: Props = $props();
  const t = translator({ screen: ['Bildschirm {n}', 'Screen {n}'] });

  /** While something is carried, the mouse belongs to this window on all monitors. */
  const EVERYWHERE: Rect = { x: -100_000, y: -100_000, w: 200_000, h: 200_000 };
  const habits = $derived(app.settings.companion);
  const climbs = $derived(habits.climb && !habits.behind);
  const screens = $derived(app.env.monitors);
  const others = $derived(screens.flatMap((s, i) => (i === monitor ? [] : [{ index: i, label: t('screen', { n: i + 1 }) + (s.name ? ` (${s.name})` : '') }])));

  const box = new Toybox();
  let members = $state.raw<readonly Member[]>([]);
  let toys = $state<Toys>();
  let ball = $state.raw<Rect>();
  let ballHeld = $state(false);
  const first = $derived(members.find((m) => m.who === 'first'));
  /** The second one was only a guest and goes home now. */
  let leaves = $state(false);
  const isAlone = (m: Member) => !m.follows || (leaves && m.who === 'second');
  /** Those that go to other monitors with the first one, and the one that goes on its own. */
  const pair = $derived(members.filter((m) => !isAlone(m)));
  const alone = $derived(members.filter(isAlone));
  const hunting = $derived(members.some((m) => m.hunting));
  /** What an animal that comes later has to know. */
  let hour = 12;
  let focus: FocusPhase = 'idle';
  let music = false;
  let platforms: readonly Platform[] = [];
  let company: Company | undefined;
  /** Those the user has put to bed. */
  let napping = $state.raw<readonly Brain[]>([]);
  /** In bed they do not go to another monitor. */
  const naps = $derived(pair.some((m) => napping.includes(m.brain)));

  const crew: Crew = {
    box,
    join(member) {
      const { brain, play, who } = member;
      const leaveToys = box.join(play, who === 'first');
      if (who === 'second') leaves = false;
      brain.onleft = (side) => (isAlone(member) ? trip : journey).left(brain, side);
      brain.onnap = (on) => (napping = on ? [...napping, brain] : napping.filter((b) => b !== brain));
      brain.onwander = () => {
        const pick = others[Math.floor(Math.random() * others.length)];
        if (pick) depart(pick.index, false);
      };
      brain.errand = (dt) => play.steer(dt) || (company?.steer(brain, dt) ?? false);
      brain.setHour(hour);
      brain.setFocus(focus);
      brain.setMusic(music);
      brain.setPlatforms(platforms);
      members = who === 'first' ? [member, ...members] : [...members, member];
      meet();
      return () => {
        leaveToys();
        members = members.filter((m) => m !== member);
        napping = napping.filter((b) => b !== brain);
        if (clicked?.member === member) menu = false;
        meet();
      };
    },
    kick: () => loop.kick(),
    openMenu: (member, e) => toggleMenu(e, member, member.area),
    closeMenu: () => (menu = false),
    stays(member) {
      if (isAlone(member)) return trip.cancel();
      if (journey.told && habits.monitor !== monitor) patch({ companion: { monitor } });
      journey.cancel();
    },
  };
  function meet(): void {
    company?.end();
    const [a, b] = members;
    company = a && b && new Company(a.brain, b.brain);
  }

  // Movement -------------------------------------------------------------------

  function showToys(): void {
    const b = box.ball;
    ball = b ? { x: b.drawX - b.r, y: b.drawY - b.r, w: b.r * 2, h: b.r * 2 } : undefined;
    toys?.show(b, box.treats);
  }
  function show(): void {
    for (const m of members) m.show();
    showToys();
  }
  const moves = () => box.moving || members.some((m) => m.brain.moving);
  const loop = new Loop((time) => {
    // After a long pause the world continues, it does not catch up.
    const dt = Math.min(time, moves() ? 0.05 : 0.6);
    box.step(dt);
    company?.tick(dt);
    for (const m of members) m.step(dt);
    journey.step(dt);
    trip.step(dt);
    showToys();
    if (moves() || hunting) return 0;
    return members.every((m) => m.asleep) ? 400 : 100;
  });

  $effect(() => {
    // Window edges only arrive while one of them roams. Old ones would leave it standing in the air.
    if (climbs && animals.some((a) => a.look.behavior !== 'sleep')) return;
    platforms = [];
    untrack(() => {
      for (const { brain } of members) {
        brain.setPlatforms(platforms);
        if (paused) brain.nap();
      }
      show();
    });
    loop.kick();
  });
  $effect(() => {
    for (const { brain } of members) brain.wakeful = habits.awake;
    loop.kick();
  });
  $effect(() => {
    // Both go when one of them likes to, but not when the first one sleeps in its corner or follows the mouse.
    const may = habits.everywhere && others.length > 0 && !naps && first?.look.behavior === 'roam';
    for (const { brain, follows } of members) brain.abroad = follows && may;
  });
  $effect(() => {
    // A window with no more than the other animal is not asked.
    if (first) void call('companion_nap', { on: naps }).catch(() => {});
  });
  $effect(() => {
    if (!paused) {
      loop.start();
      return () => loop.stop();
    }
    menu = false;
    // Nobody could take them away while it rests.
    ballHeld = false;
    box.clear();
    journey.pause();
    trip.pause();
    showToys();
  });
  $effect(() => {
    if (!paused || members.length < 2) return;
    company?.spread();
    show();
  });
  $effect(() => {
    first?.brain.listen(attention.seconds, attention.startled);
    loop.kick();
  });

  onMount(() => {
    const brains = () => members.map((m) => m.brain);
    const tell = {
      hour: () => {
        hour = new Date().getHours();
        for (const brain of brains()) brain.setHour(hour);
      },
      focus: (phase: FocusPhase) => {
        focus = phase;
        for (const brain of brains()) brain.setFocus(phase);
      },
      music: (playing: boolean) => {
        music = playing;
        for (const brain of brains()) brain.setMusic(playing);
      },
    };
    tell.hour();
    const clock = setInterval(tell.hour, 5 * 60_000);
    void call('focus_state').then((f) => tell.focus(f.phase), () => {});
    void call('media_state').then((m) => tell.music(m.playing), () => {});
    const offs = [
      on('platforms', (list) => {
        if (!climbs) return;
        platforms = list;
        for (const brain of brains()) {
          brain.setPlatforms(list);
          if (paused) brain.nap();
        }
        show();
        loop.kick();
      }),
      on('pointer', (p) => {
        for (const brain of brains()) brain.setPointer(p.x, p.y, p.idleMs);
        leaveMenu(p.x, p.y);
        if (hunting) toys?.point(p.x, p.y);
      }),
      on('focus', (f) => tell.focus(f.phase)),
      on('media', (m) => tell.music(m.available && m.playing)),
      on('companion:do', (what) => act(what, members)),
      on('companion:call', ({ to, who }) => {
        if (who !== 'second') return depart(to);
        leaves = true;
        depart(to, true, trip);
        leaves = to !== monitor;
      }),
      on('rewards', ({ gained }) => gained > 0 && reward()),
    ];
    return () => {
      clearInterval(clock);
      clearTimeout(away);
      menu = false;
      for (const off of offs) off();
    };
  });

  // Other monitors --------------------------------------------------------------

  const travel = (who: Who) => async (to: number): Promise<boolean> => {
    const [from, target] = [screens[monitor], screens[to]];
    if (!from || !target) return false;
    return call('companion_go', { to, arrival: { side: route(from, target).enter, who } }).catch(() => false);
  };
  const journey = new Journey(() => pair.map((m) => m.brain), travel('first'));
  /** Of a second animal that lives apart. It only goes when the menu sends it, or home after a visit. */
  const trip = new Journey(() => alone.map((m) => m.brain), travel('second'));
  function depart(to: number, told = true, by = journey): void {
    const [from, target] = [screens[monitor], screens[to]];
    // Called back on the way out.
    if (to === monitor) by.cancel();
    else if (from && target) by.depart(to, route(from, target).leave, told, paused);
    loop.kick();
  }

  // Ball --------------------------------------------------------------------------

  function pressBall(e: PointerEvent): void {
    if (e.button !== 0 || !box.ball) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    ballHeld = true;
    const all = members.every((m) => m.asleep);
    for (const { brain } of members) if (all || !napping.includes(brain)) brain.wakeUp();
    box.excite();
    box.ball.grab(e.clientX, e.clientY);
    loop.kick();
  }
  function moveBall(e: PointerEvent): void {
    if (!ballHeld) return;
    box.ball?.drag(e.clientX, e.clientY);
    loop.kick();
  }
  function releaseBall(): void {
    if (!ballHeld) return;
    ballHeld = false;
    box.excite();
    box.ball?.release();
    loop.kick();
  }

  // Menu and games ----------------------------------------------------------------

  /** Whose menu it is, and what it was opened on. */
  let clicked = $state.raw<{ member: Member; at: Rect }>();
  let menuRect = $state.raw<Rect>();
  function toggleMenu(e: MouseEvent, member: Member | undefined, at: Rect): void {
    e.preventDefault();
    if (!member) return;
    menu = !menu || clicked?.member !== member;
    clicked = { member, at };
    loop.kick();
  }
  const HUNT_SECONDS = 30;
  /** `whom` are those it is meant for. The ball and the red dot are for everybody who is not in bed. */
  function act(what: CompanionAct, whom: readonly Member[]): void {
    menu = false;
    if (paused) return;
    if (what === 'putAway') {
      ballHeld = false;
      box.putAway();
    } else {
      if (!journey.told && whom.some((m) => m.follows)) journey.cancel();
      // Without motion nothing can be hunted, but they are glad about it.
      if (prefersReducedMotion.current && what !== 'nap') for (const { brain } of whom) brain.pet(60);
      else play(what, whom);
    }
    show();
    loop.kick();
  }
  function play(what: Exclude<CompanionAct, 'putAway'>, whom: readonly Member[]): void {
    const wake = () => {
      for (const { brain } of whom) brain.wakeUp();
    };
    if (what === 'laser') {
      const seconds = hunting ? 0 : HUNT_SECONDS;
      for (const m of members) if (whom.includes(m) || !napping.includes(m.brain)) m.brain.hunt(seconds);
    } else if (what === 'nap') {
      if (whom.every((m) => m.brain.pose === 'sleep')) wake();
      else for (const { brain } of whom) brain.doze();
    } else if (what === 'ball') {
      wake();
      if (whom[0]) box.throwBall(whom[0].play, habits.toy);
    } else {
      wake();
      whom.forEach(treat);
    }
  }
  const treat = (to: Member) => box.drop(treatFor(skinDef(to.look.skin).species), to.play);
  /** Something the user has done brought a treat. Nobody is woken for it, and nobody is disturbed while he works. */
  function reward(): void {
    if (!first || paused || first.asleep || focus === 'work' || prefersReducedMotion.current) return;
    treat(first);
    show();
    loop.kick();
  }
  function send(to: number, { follows }: Member): void {
    menu = false;
    if (!follows) return depart(to, true, trip);
    patch({ companion: { monitor: to } });
    // At home there already, but it has been somewhere else.
    if (habits.monitor === to) depart(to);
  }

  $effect(() => {
    for (const m of members) m.brain.waiting = menu && clicked?.member === m;
  });
  /** Behind the windows its menu could not be read, and it would vanish from the hand. */
  const front = $derived(habits.behind && (menu || members.some((m) => m.held)));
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
    const near = [clicked?.member.area, ball, menuRect].some((r) => r && px > r.x - MENU_PX && py > r.y - MENU_PX && px < r.x + r.w + MENU_PX && py < r.y + r.h + MENU_PX);
    if (!menu || near) {
      clearTimeout(away);
      away = undefined;
    } else away ??= setTimeout(() => (menu = false), MENU_MS);
  }

  // Areas that accept the mouse ------------------------------------------------

  $effect(() => {
    body = first?.area;
  });
  $effect(() => {
    if (ballHeld || members.some((m) => m.held)) touchable = [EVERYWHERE];
    else if (paused) touchable = [];
    else {
      const list = [...members.map((m) => m.area), ...(ball ? [ball] : [])].map((r) => ({ x: r.x - PAD, y: r.y - PAD, w: r.w + 2 * PAD, h: r.h + 2 * PAD }));
      touchable = menu && menuRect ? [...list, menuRect] : list;
    }
  });
</script>

<div class="animals">
  {#each animals as animal (animal.who)}<Pet {animal} {crew} {monitor} {paused} {width} {ground} />{/each}
</div>
<Toys bind:this={toys} size={Math.round(BASE_SIZE * (animals[0]?.look.size ?? 1))} laser={hunting && !paused} />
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
    oncontextmenu={(e) => toggleMenu(e, first ?? members[0], ball!)}
  ></div>
{/if}
{#if menu && clicked}
  {#key clicked}
    {const { member, at } = $derived(clicked)}
    <CompanionMenu
      {at}
      {width}
      {height}
      name={member.look.name}
      asleep={member.asleep}
      toy={habits.toy}
      there={ball && box.ball?.kind}
      laser={hunting}
      monitors={others}
      both={member.follows && pair.length > 1}
      onact={(what) => act(what, [member])}
      onsend={(to) => send(to, member)}
      onsettings={() => {
        menu = false;
        void attempt(() => call('open_hub', { page: 'companion', tab: member.who }));
      }}
      bind:rect={menuRect}
    />
  {/key}
{/if}

<style>
  /* One in the hand is in front of the others, but not in front of a bubble. */
  .animals { isolation: isolate; }
  .touch { position: absolute; left: 0; top: 0; border-radius: 40%; pointer-events: auto; cursor: grab; touch-action: none; }
  .held { cursor: grabbing; }
</style>
