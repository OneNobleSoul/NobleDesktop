// Life between the poses: blends from one pose to the next and adds steps, breath, blinks
// and small habits on top. Knows nothing about the DOM.
import type { Pose } from '../skins';
import type { Build } from './builds';
import { gallop, stride, step } from './gait';
import { poseRig } from './poses';
import { copyRig, RIG_KEYS, STAND, type Rig } from './rig';

export interface MotionInput {
  pose: Pose;
  /** Distance walked since the last step, in rig units. Undefined walks at a normal pace. */
  travel?: number;
  /** Turn of the whole body in degrees while it flies or dangles. */
  tilt: number;
  squash: number;
  /** 1 faces right, -1 left. */
  side: number;
  /** Music is playing. */
  nod: boolean;
  gazeX: number;
  gazeY: number;
}

/** How fast a pose is taken, larger is quicker. */
const PACE: Partial<Record<Pose, number>> = { jump: 16, fall: 12, hang: 12, run: 13, alert: 12, sleep: 3.2, loaf: 4.5, stretch: 4.5 };
const LIVELY: readonly Pose[] = ['walk', 'run', 'jump', 'fall', 'hang'];
const BUSY: readonly Pose[] = ['happy', 'groom', 'stretch'];
const TAU = Math.PI * 2;

export class Motion {
  readonly rig: Rig = { ...STAND };
  /** Phase of the tail wave. */
  sway = 0;
  gazeX = 0;
  gazeY = 0;
  /** Runs from 1 to -1 while the animal turns around. */
  side = 1;
  private readonly base: Rig = { ...STAND };
  private target: Rig;
  private pose: Pose;
  private readonly rests: Map<Pose, Rig> = new Map();
  private time = 0;
  private phase = 0;
  private go = 0;
  private beat = 0;
  private inPose = 0;
  private blinkIn = 2;
  private blink = 0;
  private twitchIn = 5;
  private twitch = 0;
  private twitchLeft = true;
  private settling = 0;
  private following = false;

  constructor(private readonly build: Build, pose: Pose, private readonly random: () => number = Math.random) {
    this.pose = pose;
    this.target = this.rest(pose);
    this.snap(pose);
  }

  private rest(pose: Pose): Rig {
    let rig = this.rests.get(pose);
    if (!rig) this.rests.set(pose, (rig = poseRig(pose, this.build)));
    return rig;
  }

  /** Takes a pose at once and stands still, for thumbnails. */
  snap(pose: Pose): void {
    this.pose = pose;
    this.target = this.rest(pose);
    copyRig(this.target, this.base);
    this.go = pose === 'walk' || pose === 'run' ? 1 : 0;
    this.phase = pose === 'run' ? 0.42 : 0.12;
    this.inPose = pose === 'groom' ? 0.6 : pose === 'stretch' ? 1.2 : 0;
    copyRig(this.base, this.rig);
    this.habits(pose);
  }

  /** Milliseconds until the next picture is worth drawing. 0 asks for every frame. */
  get wait(): number {
    if (this.settling > 0.35 || Math.abs(this.side) < 1 || LIVELY.includes(this.pose)) return 0;
    if (this.following || this.blink > 0 || this.twitch > 0 || BUSY.includes(this.pose)) return 32;
    return this.pose === 'sleep' ? 140 : this.beat > 0.02 ? 64 : 100;
  }

  step(dt: number, input: MotionInput): void {
    const { pose } = input;
    if (pose !== this.pose) {
      this.pose = pose;
      this.target = this.rest(pose);
      this.inPose = 0;
    }
    this.time += dt;
    this.inPose += dt;
    const k = 1 - Math.exp(-(PACE[pose] ?? 9) * dt);
    this.settling = 0;
    for (const key of RIG_KEYS) {
      const gap = this.target[key] - this.base[key];
      this.settling = Math.max(this.settling, Math.abs(gap));
      this.base[key] += gap * k;
    }
    // On four legs without moving is simply standing.
    const walking = (pose === 'walk' || pose === 'run') && input.travel !== 0;
    this.go += ((walking ? 1 : 0) - this.go) * (1 - Math.exp(-12 * dt));
    this.beat += ((input.nod && !walking && pose !== 'sleep' ? 1 : 0) - this.beat) * (1 - Math.exp(-3 * dt));
    const look = 1 - Math.exp(-9 * dt);
    this.following = Math.abs(input.gazeX - this.gazeX) + Math.abs(input.gazeY - this.gazeY) > 0.05;
    this.gazeX += (input.gazeX - this.gazeX) * look;
    this.gazeY += (input.gazeY - this.gazeY) * look;
    this.side += (input.side - this.side) * (1 - Math.exp(-22 * dt));
    if (Math.abs(input.side - this.side) < 0.02) this.side = input.side;
    if (walking) this.phase += (input.travel ?? (pose === 'run' ? 330 : 62) * dt) / stride(pose === 'run', this.build.hops === true);
    this.sway += dt * (pose === 'sleep' ? 0.5 : pose === 'happy' || pose === 'fall' ? 7 : walking ? 5 : 1.7);

    copyRig(this.base, this.rig);
    this.rig.rot += input.tilt;
    this.rig.squash += input.squash;
    this.rig.yaw *= Math.abs(this.side);
    this.habits(pose);
    this.breathe(pose);
    this.nerves(dt, pose);
  }

  private breathe(pose: Pose): void {
    const r = this.rig;
    const asleep = pose === 'sleep';
    const b = Math.sin(this.time * (asleep ? 1.5 : 2.3));
    r.midR += b * (asleep ? 1.1 : 0.55);
    r.chestR += b * 0.5;
    r.headY -= b * (asleep ? 0.5 : 0.7);
    if (this.beat > 0.01) {
      const n = Math.sin(this.time * TAU * 1.85) * this.beat;
      r.headY += n * 2.2;
      r.headRot += Math.sin(this.time * TAU * 0.925) * 4 * this.beat;
      r.tailC += n * 5;
    }
  }

  /** Blinks and ear twitches at random moments. */
  private nerves(dt: number, pose: Pose): void {
    const r = this.rig;
    if (this.blink > 0) {
      this.blink = Math.max(0, this.blink - dt / 0.17);
      r.eyes *= 1 - Math.sin(this.blink * Math.PI) ** 0.7;
      if (this.blink === 0) this.blinkIn = this.random() < 0.2 ? 0.12 : 2 + this.random() * 4.5;
    } else if (pose !== 'sleep' && (this.blinkIn -= dt) <= 0) this.blink = 1;

    if (this.twitch > 0) {
      this.twitch = Math.max(0, this.twitch - dt / 0.34);
      const turn = Math.sin(this.twitch * Math.PI * 3) * 13 * this.twitch;
      if (this.twitchLeft) r.earL -= turn;
      else r.earR += turn;
      if (this.twitch === 0) this.twitchIn = (pose === 'sleep' ? 7 : 3) + this.random() * 7;
    } else if ((this.twitchIn -= dt) <= 0) {
      this.twitch = 1;
      this.twitchLeft = this.random() < 0.5;
    }
  }

  private habits(pose: Pose): void {
    const r = this.rig;
    const t = this.inPose;
    if (this.go > 0.01) {
      if (pose === 'run' || this.build.hops) gallop(r, this.phase, this.go, pose === 'run' ? 1 : 0.45);
      else step(r, this.phase, this.go);
    }
    if (pose === 'happy') {
      // Kneading: the front paws press in turn while the head leans into the hand.
      const press = Math.sin(t * 7.5);
      r.fnY -= Math.max(0, press) * 6;
      r.ffY -= Math.max(0, -press) * 6;
      r.chestY += press * 0.8;
      r.headRot += Math.sin(t * 2.2) * 5;
      r.headY -= Math.abs(press);
    } else if (pose === 'groom') {
      const lick = Math.sin(t * 6.5);
      r.headY += lick * 2.4;
      r.headRot += lick * 2;
      r.fnY += lick * -1.6;
      r.tongue *= 0.35 + 0.65 * Math.max(0, lick * 0.5 + 0.5);
    } else if (pose === 'stretch') {
      const reach = Math.min(1, t / 0.9) + Math.sin(t * 24) * 0.05 * Math.min(1, t);
      r.fnX += reach * 4;
      r.ffX += reach * 5;
      r.hipY -= reach * 3;
      r.mouth *= Math.min(1, t * 1.3);
      r.tongue *= Math.min(1, t * 1.3);
    } else if (pose === 'alert') {
      r.fnY += Math.sin(t * 3) * 1.4;
      r.tailC += Math.max(0, Math.sin(t * 2.1)) * 16;
    } else if (pose === 'fall') {
      const a = Math.sin(t * 13);
      r.fnY += a * 5; r.ffY -= a * 5; r.hnY -= a * 4; r.hfY += a * 4;
    } else if (pose === 'hang') {
      const a = Math.sin(this.time * 3.1);
      r.fnX += a * 1.6; r.ffX += a * 2; r.hnX += a * 2.6; r.hfX += a * 3;
    }
  }
}
