/** Fixed-size particle store. Nothing is allocated after construction. */
export class Pool {
  readonly x: Float32Array;
  readonly y: Float32Array;
  readonly vx: Float32Array;
  readonly vy: Float32Array;
  /** Size in px or depth 0..1, depending on the system. */
  readonly size: Float32Array;
  readonly angle: Float32Array;
  readonly spin: Float32Array;
  readonly phase: Float32Array;
  readonly age: Float32Array;
  readonly life: Float32Array;
  /** Index of the sprite. */
  readonly look: Uint8Array;
  readonly #fields: (Float32Array | Uint8Array)[];
  count = 0;

  constructor(readonly capacity: number) {
    const field = () => new Float32Array(capacity);
    this.x = field();
    this.y = field();
    this.vx = field();
    this.vy = field();
    this.size = field();
    this.angle = field();
    this.spin = field();
    this.phase = field();
    this.age = field();
    this.life = field();
    this.look = new Uint8Array(capacity);
    this.#fields = [this.x, this.y, this.vx, this.vy, this.size, this.angle, this.spin, this.phase, this.age, this.life, this.look];
  }

  /** Index of a new particle, or -1 when the pool is full. All fields still hold old values. */
  add(): number {
    return this.count < this.capacity ? this.count++ : -1;
  }

  /** The last particle takes the free place, so iterate backwards while removing. */
  remove(i: number): void {
    const last = --this.count;
    if (i !== last) for (const f of this.#fields) f[i] = f[last]!;
  }
}
