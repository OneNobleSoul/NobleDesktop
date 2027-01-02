// Behaviour of the companion: decides what to do next and reacts to the user. No DOM in
// here. The overlay feeds it with events, calls `tick` and draws what it finds.
import type { CompanionBehavior, FocusPhase, Platform } from '../types';
import { choose, isNight, LASTS, type Mood, type Wish } from './brain/mood';
import { Mover, type Side } from './brain/mover';
import type { Pose } from './skins';

const ALONE_MS = 180_000;
/** After such a long time it is glad to see the user. */
const MISSED_MS = 600_000;
const YAWN = 2;

export class Brain extends Mover {
  readonly gaze = { x: 0, y: 0 };
  /** Raised for every heart while the animal is petted. */
  onheart: () => void = () => {};
  /** It would like to see another monitor. */
  onwander: () => void = () => {};
  /** The user has put it to bed, or somebody has woken it. */
  onnap: (on: boolean) => void = () => {};
  /** It has walked off the screen on this side and waits there. */
  onleft: (side: Side) => void = () => {};
  /** Something to play with. Returns true while the animal is busy with it. */
  errand: ((dt: number) => boolean) | null = null;
  /** Set for reduced motion: poses change, but nothing moves across the screen. */
  still = false;
  /** Keeps so many px away from the corner and from the pointer, where another animal is. */
  beside = 0;
  /** A place next to somebody who sleeps, or null. */
  bedside: () => number | null = () => null;

  private readonly mood: Mood = { calm: false, alone: false, night: false, wakeful: false, awake: 0, windows: false, abroad: false, cosy: false };
  private music = false;
  private listening = 0;
  private purr = 0;
  private heartIn = 0;
  /** Seconds a woken sleeper stays up before it goes back to its corner. */
  private woken = 0;
  private pointerX = -1;
  private pointerY = -1;
  private idleMs = 0;
  /** `idleMs` before the last event. */
  private away = 0;
  /** Seconds since the pointer moved. */
  private quiet = 60;
  private pounceIn = 1;
  private glanceIn = 2;
  private glanceX = 0;
  private glanceY = 0;
  /** On its way off the screen. */
  private exit: Side | null = null;
  private hurries = false;
  private busy = false;
  private stays = false;
  private missed = false;
  private ordered = false;
  /** It is on the way to its `bedside`. */
  private tired = false;
  /** Seconds it still hunts the red dot at the pointer. */
  private laser = 0;

  constructor(size: number, private mode: CompanionBehavior = 'roam', private readonly random: () => number = Math.random) {
    super(size);
    this.idle = () => this.next();
  }

  /** The user has put it to bed. It sleeps until somebody wakes it. */
  private get napping(): boolean {
    return this.ordered;
  }
  private set napping(on: boolean) {
    if (on === this.ordered) return;
    this.ordered = on;
    this.onnap(on);
  }

  /** Puts the animal on the ground of a screen. */
  place(width: number, ground: number): void {
    this.setWorld(width, ground);
    this.on = null;
    this.x = this.mode === 'sleep' ? this.home : this.world.clamp(width * 0.76, null);
    this.y = ground;
    if (this.mode === 'sleep') this.rest('sleep', 60);
    else this.rest('sit', 2.5);
  }

  // Other monitors ---------------------------------------------------------------

  set abroad(on: boolean) {
    this.mood.abroad = on;
  }

  /** Walks off the screen, or runs, and tells when it is gone. */
  leave(side: Side, fast = false): void {
    this.napping = false;
    this.exit = side;
    this.hurries = fast;
    if (this.act === 'rest') this.left = Math.min(this.left, 0.2);
    else if (this.act === 'go') this.next();
  }

  /** Changes its mind about leaving. */
  stay(): void {
    if (!this.exit) return;
    this.exit = null;
    // Otherwise it would still walk to its goal beside the screen.
    if (!this.comeIn() && this.act === 'go') this.rest('sit', 0.5);
  }

  /** Walks back onto the screen when a part of it is outside. */
  private comeIn(): boolean {
    if (this.act !== 'rest' && this.act !== 'go') return false;
    const inside = this.world.clamp(this.x, this.on);
    if (Math.abs(inside - this.x) < 1) return false;
    if (this.still) this.x = inside;
    else this.goTo(inside, false);
    return !this.still;
  }

  /** Comes onto the screen from one side, `behind` px after another animal. */
  enter(side: Side, behind = 0): void {
    this.exit = null;
    this.on = null;
    this.y = this.world.ground;
    const way = this.size * (behind ? 0.4 + this.random() * 0.3 : 1.2 + this.random() * 2.5);
    const goal = this.world.clamp(side === 'left' ? way : this.world.width - way, null);
    this.x = this.still ? goal : this.outside(side) + (side === 'left' ? -behind : behind);
    this.rest('sit', 2.5);
    if (!this.still) this.goTo(goal, false);
  }

  /** Falls out of a hand that came from another monitor. */
  fallFrom(x: number, y: number, vx: number, vy: number): void {
    this.exit = null;
    this.x = x;
    this.y = Math.min(y, this.world.ground);
    this.drop(vx, vy);
  }

  override grab(x: number, y: number): void {
    this.exit = null;
    this.napping = false;
    super.grab(x, y);
  }

  private goOut(side: Side): void {
    if (this.still) this.x = this.outside(side);
    if (this.x <= this.outside('left') + 1 || this.x >= this.outside('right') - 1) {
      this.exit = null;
      this.rest('walk', Infinity);
      return this.onleft(side);
    }
    const edge = this.on;
    const { margin, width } = this.world;
    // A window that reaches the edge of the screen is as good as the ground.
    if (!edge || (side === 'left' ? edge.x <= margin : edge.x + edge.w >= width - margin)) return this.walkOut(side, this.hurries);
    this.leap(null, side === 'left' ? edge.x - this.size : edge.x + edge.w + this.size, this.hurries);
  }

  get behavior(): CompanionBehavior {
    return this.mode;
  }
  set behavior(mode: CompanionBehavior) {
    if (mode === this.mode) return;
    this.mode = mode;
    this.napping = false;
    this.woken = 0;
    if (this.act === 'rest') this.left = Math.min(this.left, 0.3);
  }

  // What happens around the animal ---------------------------------------------

  /** Pointer on this screen. Negative values mean that the position is unknown. */
  setPointer(x: number, y: number, idleMs: number): void {
    this.idleMs = idleMs;
    const alone = idleMs > ALONE_MS;
    if (this.mood.alone && !alone && this.pose === 'sleep' && this.act === 'rest') this.left = Math.min(this.left, 0.5 + this.random() * 3);
    if (this.mood.alone && !alone && this.mode !== 'sleep') this.missed = this.away > MISSED_MS;
    this.away = idleMs;
    this.mood.alone = alone;
    if (x < 0 || y < 0) {
      this.pointerX = -1;
      return;
    }
    if (Math.abs(x - this.pointerX) + Math.abs(y - this.pointerY) > 3) this.quiet = 0;
    this.pointerX = x;
    this.pointerY = y;
  }

  /** Keeps it from falling asleep by itself. Its bed at home and a nap the user wants stay. */
  set wakeful(on: boolean) {
    this.mood.wakeful = on;
    if (on && this.act === 'rest' && this.pose === 'sleep' && this.mode !== 'sleep' && !this.napping) this.left = Math.min(this.left, 0.5);
  }

  setHour(hour: number): void {
    this.mood.night = isNight(hour);
  }

  setFocus(phase: FocusPhase): void {
    const work = phase === 'work';
    if (work === this.mood.calm) return;
    this.mood.calm = work;
    if (this.act !== 'rest' || this.listening > 0 || this.napping) return;
    if (work) this.left = Math.min(this.left, 1.5);
    else if (phase !== 'idle') this.rest('stretch', 2.6);
  }

  setMusic(playing: boolean): void {
    this.music = playing;
  }

  override setPlatforms(list: readonly Platform[]): boolean {
    const carried = super.setPlatforms(list);
    this.mood.windows = this.world.platforms.length > 0;
    if (carried && this.act === 'rest' && this.pose !== 'sleep') this.rest('alert', Math.max(this.left, 1.4));
    return carried;
  }

  /** A speech bubble is open: stay, look at the user. 0 ends it. */
  listen(seconds: number, startled = false): void {
    this.listening = seconds;
    if (seconds > 0 && (this.act === 'rest' || this.act === 'go')) this.rest(startled ? 'alert' : 'sit', 1);
  }

  /** The hand moves over the fur, `distance` in px. */
  pet(distance: number): void {
    if (this.act === 'air' || this.act === 'held' || this.act === 'crouch') return;
    this.purr = Math.min(120, this.purr + distance);
    if (this.purr < 45) return;
    this.napping = false;
    this.woken = 9;
    this.rest('happy', 1.8);
    if (this.heartIn <= 0) {
      this.heartIn = 0.42;
      this.onheart();
    }
  }

  /** Lies down wherever it is and sleeps until it is woken. Only moves over when somebody lies there already. */
  doze(): void {
    this.laser = 0;
    this.napping = true;
    if (this.act === 'air' || this.act === 'held' || this.comeIn()) return;
    const there = this.bedside();
    if (there !== null && !this.still && Math.abs(there - this.x) < this.size) this.goTo(there, false);
    else this.rest('sleep', 600);
  }
  wakeUp(): void {
    this.napping = false;
    this.woken = 20;
    if (this.pose === 'sleep') this.rest('stretch', 2.4);
  }

  /** Runs after the pointer for a while, whatever its character is. */
  hunt(seconds: number): void {
    this.napping = false;
    this.laser = seconds;
  }
  get hunting(): boolean {
    return this.laser > 0;
  }

  /** It sleeps, and nobody has to wait for it. */
  get inBed(): boolean {
    return this.act === 'rest' && this.pose === 'sleep';
  }
  /** Somebody sleeps next to where it stands. That makes tired. */
  set cosy(on: boolean) {
    this.mood.cosy = on;
  }
  /** It does what it likes, and nobody needs quiet around it. */
  get available(): boolean {
    const { calm, alone, night, wakeful } = this.mood;
    return this.mode === 'roam' && this.free && this.laser === 0 && this.act !== 'held' && !calm && !alone && (!night || wakeful);
  }
  /** Nobody and nothing keeps it where it is. */
  get canStroll(): boolean {
    return this.free && !this.busy && this.pose !== 'sleep' && this.pose !== 'yawn';
  }
  private get free(): boolean {
    return !this.still && this.listening === 0 && !this.exit && !this.stays && !this.napping;
  }

  /** Waits where it is, for example while its menu is open. */
  set waiting(on: boolean) {
    this.stays = on;
    if (on && this.act === 'go') this.rest('sit', 1);
  }

  jumpForJoy(): void {
    this.napping = false;
    this.woken = 9;
    if (this.still) this.rest('happy', 2);
    else this.hop(this.size * 0.95);
  }

  /** Curls up at once on whatever is below, for as long as nothing may move. */
  nap(): void {
    if (this.act === 'air' || this.act === 'held') {
      this.on = this.world.below(this.x, this.y);
      this.y = this.world.top(this.on);
    }
    // It may have been on its way through the edge of the screen.
    this.x = this.world.clamp(this.x, this.on);
    this.gaze.x = this.gaze.y = this.body.tilt = this.body.squash = 0;
    this.rest('sleep', 1.5);
  }

  // Decisions ------------------------------------------------------------------

  tick(dt: number): void {
    if (this.pose === 'sleep') this.mood.awake = 0;
    else this.mood.awake += dt;
    this.quiet += dt;
    this.heartIn -= dt;
    this.purr = Math.max(0, this.purr - dt * 25);
    if (this.listening > 0) this.listening = Math.max(0, this.listening - dt);
    if (this.act === 'rest' && this.pose !== 'sleep') this.woken -= dt;
    this.body.nod = this.music && this.act === 'rest' && (this.pose === 'sit' || this.pose === 'loaf');
    this.laser = Math.max(0, this.laser - dt);
    const { free } = this;
    // Nothing is as exciting as the red dot, as long as it can be seen.
    const dot = this.laser > 0 && this.pointerX >= 0;
    this.busy = free && (dot || this.errand?.(dt) || this.laser > 0);
    if (this.busy) this.woken = Math.max(this.woken, 6);
    if (free && (this.laser > 0 || (this.mode === 'followMouse' && !this.busy))) this.chase(dt, this.laser > 0);
    this.step(dt);
    this.look(dt);
  }

  private next(): void {
    if (this.listening > 0) return this.rest(this.pose === 'alert' ? 'alert' : 'sit', 0.5);
    if (this.stays) return this.rest(this.pose === 'sleep' ? 'sleep' : 'sit', 0.5);
    if (this.exit) return this.pose === 'sleep' ? this.rest('stretch', 2.4) : this.goOut(this.exit);
    if (this.napping) return this.rest('sleep', 600);
    if (this.busy) return this.rest(this.pose === 'sleep' ? 'stretch' : 'alert', this.pose === 'sleep' ? 1.2 : 0.3);
    if (this.pose === 'yawn' && !this.mood.wakeful) return this.settle('sleep');
    if (this.tired) {
      this.tired = false;
      return this.rest('yawn', YAWN);
    }
    if (this.pose === 'sleep' && this.mode !== 'sleep' && (this.mood.wakeful || !this.mood.alone)) return this.rest('stretch', 2.4);
    if (this.missed) {
      this.missed = false;
      this.onheart();
      return this.jumpForJoy();
    }
    if (this.pose === 'walk' || this.pose === 'run') {
      // Arrived or landed. Sit down before the next idea.
      this.rest('sit', 0.8 + this.random() * 2.5);
      return;
    }
    if (this.mode === 'sleep') return this.goHome();
    const wish = choose(this.mood, this.random, this.pose === 'sit' ? 'sit' : undefined);
    if (this.mode === 'followMouse' && ['walk', 'run', 'climb', 'travel'].includes(wish)) return this.settle('sit');
    this.follow(wish);
  }

  private get home(): number {
    return this.world.right(null) - this.size * 0.25 - this.beside;
  }

  private goHome(): void {
    if (this.woken > 0) return this.settle('sit', Math.min(this.woken, 6));
    if (this.still) return this.rest('sleep', 120);
    if (this.on) return this.leap(null, this.x);
    if (Math.abs(this.x - this.home) > this.size * 0.4) return this.goTo(this.home, false);
    this.facing = 'left';
    this.rest('sleep', 120);
  }

  private settle(pose: Pose, seconds?: number): void {
    const [min, max] = LASTS[pose] ?? [3, 6];
    this.rest(pose, seconds ?? (min + this.random() * (max - min)) * (this.mood.night && pose === 'sleep' ? 4 : 1));
    if (pose !== 'sleep' && this.pointerX >= 0 && this.quiet < 5) this.face(this.pointerX);
  }

  private follow(wish: Wish): void {
    if (wish === 'sleep' && this.pose !== 'sleep') {
      const there = this.still ? null : this.bedside();
      if (there === null || Math.abs(there - this.x) < this.size * 0.15) return this.rest('yawn', YAWN);
      this.tired = true;
      return this.goTo(there, false);
    }
    if (wish !== 'walk' && wish !== 'run' && wish !== 'climb' && wish !== 'travel') return this.settle(wish);
    if (this.still) return this.settle('sit');
    if (wish === 'travel') {
      this.settle('sit', 1);
      return this.onwander();
    }
    if (wish === 'climb') {
      const { platforms } = this.world;
      const others = platforms.filter((p) => p.hwnd !== this.on?.hwnd);
      const pick = Math.floor(this.random() * (others.length + (this.on ? 1 : 0)));
      const goal = others[pick] ?? null;
      if (!goal && !this.on) return this.settle('sit');
      return this.leap(goal, this.world.clamp(this.x, goal) + (this.random() - 0.5) * this.size * 3);
    }
    const far = this.size * (wish === 'run' ? 4 + this.random() * 9 : 1.5 + this.random() * 5);
    const min = this.world.left(this.on);
    const max = this.world.right(this.on);
    if (max - min < this.size * 0.8) return this.settle('groom');
    // Prefer the side with more room, so it does not stick to the corners.
    const right = this.random() < (max - this.x) / (max - min);
    this.goTo(this.x + (right ? far : -far), wish === 'run');
  }

  /** The pointer, or the nearer side of it while another animal is right there. */
  private atPointer(): number {
    const { pointerX, beside } = this;
    const near = this.world.clamp(pointerX + (this.x < pointerX ? -beside : beside), this.on);
    if (Math.abs(near - pointerX) >= beside * 0.9) return near;
    return this.world.clamp(pointerX + (this.x < pointerX ? beside : -beside), this.on);
  }

  /** Runs after the pointer and plays with it while it rests nearby. `wild` is for the red dot. */
  private chase(dt: number, wild: boolean): void {
    if (this.pointerX < 0 || (this.idleMs > 25_000 && !wild) || (this.act !== 'rest' && this.act !== 'go')) return;
    if (this.pose === 'happy' || this.pose === 'stretch') return;
    if (wild && this.pose === 'sleep') return this.rest('stretch', 1.2);
    const target = this.atPointer();
    const gap = Math.abs(target - this.x);
    if (gap > this.size * (this.act === 'go' ? 0.5 : 0.95)) {
      this.goTo(target - Math.sign(target - this.x) * this.size * 0.4, wild || gap > this.size * (this.pose === 'run' ? 0.9 : 1.5));
      return;
    }
    if (this.act === 'go') return this.rest('alert', wild ? 0.3 : 1.2);
    if (this.quiet < (wild ? 0.2 : 0.7)) return;
    const under = this.world.below(this.pointerX, this.pointerY);
    if (under?.hwnd !== this.on?.hwnd) return this.leap(under, this.pointerX);
    if (this.quiet > 25 && !wild) return;
    this.pounceIn -= dt;
    if (this.pounceIn > 0) return;
    this.pounceIn = (2.2 + this.random() * 3.5) * (wild ? 0.25 : 1);
    this.face(this.pointerX);
    if (this.random() < 0.6) this.hop(Math.max(this.size * 0.4, Math.min(this.size * 2, this.y - this.size * 0.6 - this.pointerY)), target);
    else this.rest('alert', 1.6);
  }

  private look(dt: number): void {
    const g = this.gaze;
    if (this.listening > 0 || this.pose === 'sleep') {
      g.x = g.y = 0;
      return;
    }
    const dx = this.pointerX - this.x;
    const dy = this.pointerY - (this.y - this.size * 0.5);
    if (this.pointerX >= 0 && this.quiet < 6 && Math.hypot(dx, dy) < this.size * 9) {
      const calm = this.act === 'go' ? 0.4 : 1;
      g.x = Math.max(-1, Math.min(1, dx / (this.size * 2.6))) * calm;
      g.y = Math.max(-1, Math.min(1, dy / (this.size * 2.2))) * calm;
      return;
    }
    this.glanceIn -= dt;
    if (this.glanceIn <= 0) {
      this.glanceIn = 1.6 + this.random() * 4;
      const away = this.random() < 0.55;
      this.glanceX = away ? this.random() * 1.6 - 0.8 : 0;
      this.glanceY = away ? this.random() * 0.9 - 0.5 : 0;
    }
    g.x = this.glanceX;
    g.y = this.glanceY;
  }
}
