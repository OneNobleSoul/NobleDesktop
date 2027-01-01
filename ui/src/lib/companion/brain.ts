// Behaviour of the companion: decides what to do next and reacts to the user. No DOM in
// here. The overlay feeds it with events, calls `tick` and draws what it finds.
import type { CompanionBehavior, FocusPhase, Platform } from '../types';
import { choose, isNight, LASTS, type Mood, type Wish } from './brain/mood';
import { Mover } from './brain/mover';
import type { Pose } from './skins';

const ALONE_MS = 180_000;

export class Brain extends Mover {
  readonly gaze = { x: 0, y: 0 };
  /** Raised for every heart while the animal is petted. */
  onheart: () => void = () => {};
  /** Set for reduced motion: poses change, but nothing moves across the screen. */
  still = false;

  private readonly mood: Mood = { calm: false, alone: false, night: false, awake: 0, windows: false };
  private music = false;
  private listening = 0;
  private purr = 0;
  private heartIn = 0;
  /** Seconds a woken sleeper stays up before it goes back to its corner. */
  private woken = 0;
  private pointerX = -1;
  private pointerY = -1;
  private idleMs = 0;
  /** Seconds since the pointer moved. */
  private quiet = 60;
  private pounceIn = 1;
  private glanceIn = 2;
  private glanceX = 0;
  private glanceY = 0;

  constructor(size: number, private mode: CompanionBehavior = 'roam', private readonly random: () => number = Math.random) {
    super(size);
    this.idle = () => this.next();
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

  get behavior(): CompanionBehavior {
    return this.mode;
  }
  set behavior(mode: CompanionBehavior) {
    if (mode === this.mode) return;
    this.mode = mode;
    this.woken = 0;
    if (this.act === 'rest') this.left = Math.min(this.left, 0.3);
  }

  // What happens around the animal ---------------------------------------------

  /** Pointer on this screen. Negative values mean that the position is unknown. */
  setPointer(x: number, y: number, idleMs: number): void {
    this.idleMs = idleMs;
    const alone = idleMs > ALONE_MS;
    if (this.mood.alone && !alone && this.pose === 'sleep' && this.act === 'rest') this.left = Math.min(this.left, 0.5 + this.random() * 3);
    this.mood.alone = alone;
    if (x < 0 || y < 0) return;
    if (Math.abs(x - this.pointerX) + Math.abs(y - this.pointerY) > 3) this.quiet = 0;
    this.pointerX = x;
    this.pointerY = y;
  }

  setHour(hour: number): void {
    this.mood.night = isNight(hour);
  }

  setFocus(phase: FocusPhase): void {
    const work = phase === 'work';
    if (work === this.mood.calm) return;
    this.mood.calm = work;
    if (this.act !== 'rest' || this.listening > 0) return;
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
    this.woken = 9;
    this.rest('happy', 1.8);
    if (this.heartIn <= 0) {
      this.heartIn = 0.42;
      this.onheart();
    }
  }

  jumpForJoy(): void {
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
    if (this.mode === 'followMouse' && !this.still && this.listening === 0) this.chase(dt);
    this.step(dt);
    this.look(dt);
  }

  private next(): void {
    if (this.listening > 0) return this.rest(this.pose === 'alert' ? 'alert' : 'sit', 0.5);
    if (this.pose === 'sleep' && this.mode !== 'sleep' && !this.mood.alone) return this.rest('stretch', 2.4);
    if (this.pose === 'walk' || this.pose === 'run') {
      // Arrived or landed. Sit down before the next idea.
      this.rest('sit', 0.8 + this.random() * 2.5);
      return;
    }
    if (this.mode === 'sleep') return this.goHome();
    const wish = choose(this.mood, this.random, this.pose === 'sit' ? 'sit' : undefined);
    if (this.mode === 'followMouse' && ['walk', 'run', 'climb'].includes(wish)) return this.settle('sit');
    this.follow(wish);
  }

  private get home(): number {
    return this.world.right(null) - this.size * 0.25;
  }

  private goHome(): void {
    if (this.woken > 0) return this.settle('sit', Math.min(this.woken, 6));
    if (this.still) return this.rest('sleep', 120);
    if (this.on) return this.leap(null, this.x < this.world.width / 2 ? this.world.right(this.on) + this.size : this.x);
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
    if (wish !== 'walk' && wish !== 'run' && wish !== 'climb') return this.settle(wish);
    if (this.still) return this.settle('sit');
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

  /** Runs after the pointer and plays with it while it rests nearby. */
  private chase(dt: number): void {
    if (this.pointerX < 0 || this.idleMs > 25_000 || (this.act !== 'rest' && this.act !== 'go')) return;
    if (this.pose === 'happy' || this.pose === 'stretch') return;
    const target = this.world.clamp(this.pointerX, this.on);
    const gap = Math.abs(target - this.x);
    if (gap > this.size * (this.act === 'go' ? 0.5 : 0.95)) {
      this.goTo(target - Math.sign(target - this.x) * this.size * 0.4, gap > this.size * (this.pose === 'run' ? 0.9 : 1.5));
      return;
    }
    if (this.act === 'go') return this.rest('alert', 1.2);
    if (this.quiet < 0.7) return;
    const under = this.world.below(this.pointerX, this.pointerY);
    if (under?.hwnd !== this.on?.hwnd) return this.leap(under, this.pointerX);
    if (this.quiet > 25) return;
    this.pounceIn -= dt;
    if (this.pounceIn > 0) return;
    this.pounceIn = 2.2 + this.random() * 3.5;
    this.face(this.pointerX);
    if (this.random() < 0.6) this.hop(Math.max(this.size * 0.4, Math.min(this.size * 2, this.y - this.size * 0.6 - this.pointerY)), this.pointerX);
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
