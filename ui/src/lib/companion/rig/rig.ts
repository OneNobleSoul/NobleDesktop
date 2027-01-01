// The skeleton: a flat set of numbers. A pose is one set of values, an animation moves
// between them, so every pose change is smooth without extra drawings.
// Units: 200 = height of the drawing. Ground is y = 0, up is negative, the animal looks right.

export interface Rig {
  hipX: number; hipY: number; hipR: number;
  /** Offset of the middle of the back from the straight line, negative arches up. */
  midY: number; midR: number;
  chestX: number; chestY: number; chestR: number;
  headX: number; headY: number; headRot: number;
  /** -1 left, 0 to the viewer, 1 right. */
  yaw: number;
  /** -1 up, 1 down. */
  pitch: number;
  /** 1 pricked, 0 relaxed, -1 flat. */
  ears: number;
  /** Extra turn of single ears in degrees, for twitches. */
  earL: number; earR: number;
  /** 0 closed, 1 open, above 1 wide. */
  eyes: number;
  /** 1 closed in a happy arch, -1 closed and asleep. */
  smile: number;
  /** 0 slit, 1 round. */
  pupil: number;
  mouth: number;
  tongue: number;
  blush: number;
  /** Near and far front paw, near and far hind paw. */
  fnX: number; fnY: number; ffX: number; ffY: number;
  hnX: number; hnY: number; hfX: number; hfY: number;
  /** Angle of the foot in degrees, 0 upright on the toes, 90 flat on the ground. */
  foot: number;
  /** Direction of the hind toes in degrees, 0 forward, 90 down. */
  toe: number;
  /** Radius of the thigh. */
  haunch: number;
  /** 1 swings the near hind leg up to the ear, with the knee to the front. */
  kick: number;
  /** Turn of the front paws in degrees. */
  wrist: number;
  /** Direction at the tail base in degrees, 0 right, 90 up, 180 left. */
  tailA: number;
  /** Bend per tail segment near the base and near the tip. */
  tailB: number; tailC: number;
  tailWave: number;
  /** Whole body. */
  rot: number;
  /** Height of the point the body turns around. */
  pivot: number;
  lift: number; squash: number;
  shadow: number;
  /** Legs fold into the body, 0 out, 1 hidden. */
  tuck: number;
}

/** Four relaxed legs on the ground. All poses are written as differences to this one. */
export const STAND: Readonly<Rig> = {
  hipX: -34, hipY: -50, hipR: 23, midY: 1, midR: 22.5, chestX: 25, chestY: -53, chestR: 23.5,
  headX: 47, headY: -97, headRot: 0, yaw: 0.6, pitch: 0, ears: 0.2, earL: 0, earR: 0, eyes: 1, smile: 0, pupil: 0.6,
  mouth: 0, tongue: 0, blush: 0,
  fnX: 27, fnY: 0, ffX: 37, ffY: 0, hnX: -40, hnY: 0, hfX: -29, hfY: 0,
  foot: 18, toe: 0, haunch: 18, kick: 0, wrist: 0,
  tailA: 140, tailB: -18, tailC: 16, tailWave: 1,
  rot: 0, pivot: -50, lift: 0, squash: 0, shadow: 1, tuck: 0,
};

export const RIG_KEYS = Object.keys(STAND) as (keyof Rig)[];

export const copyRig = (from: Readonly<Rig>, to: Rig): Rig => {
  for (const k of RIG_KEYS) to[k] = from[k];
  return to;
};
