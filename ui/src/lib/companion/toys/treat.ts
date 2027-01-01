// A treat: falls down, lies there and gets smaller with every bite.
import type { World } from '../brain/world';
import type { Species } from '../skins';
import { Toy } from './toy';
import { bitesOf, bittenAt, TREAT_ART } from './treat-art';

export type TreatKind = 'fish' | 'blackberry' | 'bone' | 'carrot' | 'bamboo';

const TREATS: Record<Species, TreatKind> = { cat: 'fish', fox: 'blackberry', dog: 'bone', rabbit: 'carrot', redPanda: 'bamboo' };
export const treatFor = (species: Species): TreatKind => TREATS[species];

export class Treat extends Toy {
  /** 0 whole, 1 nothing left. */
  eaten = 0;
  /** The bitten side, -1 left and 1 right. */
  side: -1 | 1 = 1;
  protected readonly bounce = 0.34;

  constructor(world: World, readonly kind: TreatKind, x: number, y: number) {
    super(world, x, y);
    this.turn = -24;
    this.spin = 70;
  }

  get r(): number {
    return this.world.size * 0.09;
  }

  /** From the centre to the edge an animal at `from` eats, as a share of its height. Negative when that edge is past the centre. */
  toEdge(from: number): number {
    return bittenAt(TREAT_ART[this.kind], bitesOf(this.eaten), this.near(from)) / 200;
  }

  /** A bite by an animal whose mouth is at `from`. The first one decides which side gets smaller. */
  bite(from: number, amount = 0.25): void {
    this.side = this.near(from);
    this.eaten = Math.min(1, this.eaten + amount);
  }

  /** Is pulled along the ground while it is eaten, so what is left stays at the mouth. */
  pull(to: number, dt: number): void {
    this.x += (to - this.x) * (1 - Math.exp(-7 * dt));
  }

  private near(from: number): -1 | 1 {
    if (this.eaten > 0) return this.side;
    return from < this.x ? -1 : 1;
  }

  protected override touch(): void {
    super.touch();
    this.spin = -this.turn * 9;
  }

  /** Tips flat onto its side. */
  protected lie(dt: number): void {
    this.vx *= Math.exp(-12 * dt);
    if (Math.abs(this.vx) < 1) this.vx = 0;
    this.x += this.vx * dt;
    this.turn *= Math.exp(-18 * dt);
  }
}
