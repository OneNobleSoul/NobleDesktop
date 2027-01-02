// How an animal plays: runs after the ball and hits it, eats its treats. Steers a body that it gets, knows no DOM
// and no clock.
import type { Mover } from '../brain/mover';
import type { Build } from '../rig/builds';
import { mouthAt, PAW_REACH } from '../rig/poses';
import type { Ball } from './ball';
import type { Toy } from './toy';
import type { Toybox } from './toybox';
import type { Treat } from './treat';

const MEAL = 2.6;
/** How far the food is in the mouth, in rig units. */
const IN_MOUTH = 5;
/** From the lifted paw to the hit, and from there to the next idea. */
const SWING = 0.34;
const AFTER = 0.5;
/** The drawing is this many units high. */
const UNITS = 200;
/** So many sizes away it still watches a ball that is not its turn. */
const IN_SIGHT = 6;

export class Play {
  /** It has eaten something. */
  onfed: () => void = () => {};

  private swing = 0;
  private struck = false;
  private steered = -1;

  constructor(readonly pet: Mover, private readonly build: () => Build, private readonly box: Toybox, private readonly random: () => number = Math.random) {}

  /** It has time to play. */
  get ready(): boolean {
    return this.steered >= this.box.steps - 1;
  }

  /** Lets the animal do something with the toys. Returns false when there is nothing to do. */
  steer(dt: number): boolean {
    this.steered = this.box.steps;
    const treat = this.nearest();
    const ball = this.box.fresh;
    if (!treat && !ball) return this.end();
    const hunts = ball !== null && (this.swing > 0 || this.box.isTurnOf(this));
    if (!treat && !hunts) return this.watch(ball!);
    const { act, pose } = this.pet;
    if (act !== 'rest' && act !== 'go') return true;
    if (pose === 'sleep') this.pet.rest('stretch', 1.2);
    if (pose === 'sleep' || pose === 'stretch') return true;
    if (treat) this.eat(treat, dt);
    else this.hunt(ball!, dt);
    return true;
  }

  private end(): false {
    this.swing = 0;
    if (this.pet.act === 'rest' && (this.pet.pose === 'bat' || this.pet.pose === 'eat')) this.pet.rest('sit', 1);
    return false;
  }

  private nearest(): Treat | undefined {
    const far = (t: Treat) => Math.abs(t.x - this.pet.x) + Math.abs(t.y - this.pet.y);
    return this.box.treats.reduce<Treat | undefined>(
      (best, t) => (t.owner === this && (!best || t.eaten > best.eaten || (t.eaten === best.eaten && far(t) < far(best))) ? t : best),
      undefined,
    );
  }

  private eat(treat: Treat, dt: number): void {
    const { pet, box } = this;
    const reach = ((mouthAt(this.build()).x - IN_MOUTH) / UNITS) * pet.size + treat.toEdge(pet.x) * box.world.size;
    if (!this.reach(treat, reach, 0.12)) return;
    if (pet.pose !== 'eat') pet.rest('eat', 1);
    pet.left = 1;
    treat.pull(pet.x + (pet.facing === 'right' ? reach : -reach), dt);
    treat.bite(pet.x, dt / MEAL);
    if (treat.eaten < 1) return;
    box.remove(treat);
    pet.rest('happy', 1.6);
    this.onfed();
  }

  /** Follows the ball with its eyes while somebody else has it. Returns false when it is too far away to care. */
  private watch(ball: Ball): boolean {
    const { pet } = this;
    if (pet.act !== 'rest' && pet.act !== 'go') return true;
    if (pet.pose === 'sleep' || Math.abs(ball.x - pet.x) > pet.size * IN_SIGHT) return this.end();
    if (pet.act === 'go' || pet.pose !== 'alert') pet.rest('alert', 0.5);
    pet.left = 0.5;
    pet.face(ball.x);
    return true;
  }

  private hunt(ball: Ball, dt: number): void {
    const { pet, box } = this;
    const { size } = pet;
    if (ball.held) {
      this.swing = 0;
      if (pet.act === 'go' || pet.pose !== 'alert') pet.rest('alert', 0.5);
      pet.left = 0.5;
      pet.face(ball.x);
      return;
    }
    if (this.swing <= 0) {
      if (!this.reach(ball, (PAW_REACH.x / UNITS) * size, 0.22)) return;
      this.swing = SWING + AFTER;
      this.struck = false;
      pet.rest('bat', 1);
    }
    this.swing -= dt;
    pet.left = 0.5;
    if (this.struck || this.swing > AFTER) return;
    this.struck = true;
    if (Math.abs(ball.x - pet.x) > size * 0.7 || Math.abs(ball.y - pet.y) > size) return;
    const hard = this.random() < 0.3;
    const partner = box.partner(this);
    if (partner) {
      // Towards the other one, in a small arc when it sits behind this one.
      const gap = partner.pet.x - ball.x;
      const speed = Math.min(size * 11, Math.max(size * 3, Math.abs(gap) * 1.1));
      ball.kick(Math.sign(gap || 1) * speed * (0.85 + this.random() * 0.3), -size * (hard ? 5 + this.random() * 4 : 1 + this.random() * 3));
    } else {
      // Away from the animal, unless the wall is there.
      const ahead = pet.facing === 'right' ? 1 : -1;
      const room = ahead > 0 ? pet.world.width - ball.x : ball.x;
      ball.kick((room < size ? -ahead : ahead) * size * (3 + this.random() * (hard ? 9 : 4)), -size * (hard ? 5 + this.random() * 5 : this.random() * 3));
    }
    box.hit(this);
  }

  /** Runs to a toy until it lies `distance` in front of the animal. True when it is there. */
  private reach(toy: Toy, distance: number, slack: number): boolean {
    const { pet } = this;
    const { size, world } = pet;
    const dx = toy.x - pet.x;
    // In the air it only follows with the eyes and runs below.
    // A window that is partly covered has several pieces.
    const beside = pet.on !== null && (toy.x < pet.on.x || toy.x > pet.on.x + pet.on.w);
    if (!toy.air && (toy.on?.hwnd !== pet.on?.hwnd || beside)) {
      pet.leap(toy.on, toy.x - Math.sign(dx || 1) * distance, true);
      return false;
    }
    const here = world.clamp(toy.x - distance, pet.on);
    const there = world.clamp(toy.x + distance, pet.on);
    // Stands on the nearer side, but where it has the room for it.
    const left = Math.abs(toy.x - here - distance) < 1;
    const right = Math.abs(there - toy.x - distance) < 1;
    const goal = left && (!right || Math.abs(here - pet.x) <= Math.abs(there - pet.x)) ? here : there;
    const gap = Math.abs(goal - pet.x);
    if (gap > size * slack) {
      // A toy that runs away is faster than a walk.
      const escapes = !toy.air && Math.abs(toy.vx) > size * 0.5;
      if (pet.act === 'go' || gap > size * slack * 1.5) pet.goTo(goal, escapes || gap > size * 1.2 || (pet.pose === 'run' && gap > size * 0.5));
      if (pet.act === 'go') return false;
    }
    if (toy.air) {
      if (pet.act === 'go' || pet.pose !== 'alert') pet.rest('alert', 0.5);
      pet.left = 0.5;
      pet.face(toy.x);
      return false;
    }
    if (pet.act === 'go') pet.rest('alert', 0.3);
    pet.facing = toy.x < pet.x ? 'left' : 'right';
    return true;
  }
}
