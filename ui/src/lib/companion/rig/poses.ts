// The twelve poses. Values not listed here come from STAND.
import type { Pose } from '../skins';
import type { Build } from './builds';
import { STAND, type Rig } from './rig';

const SIT: Partial<Rig> = {
  hipX: -17, hipY: -27, hipR: 27, midY: -1, midR: 27.5, chestX: 9, chestY: -64, chestR: 23,
  headX: 18, headY: -108, yaw: 0.35, ears: 0.3,
  fnX: 17, ffX: 29, hnX: 14, hfX: 22, hfY: -1, foot: 88, haunch: 23,
  tailA: 192, tailB: -14, tailC: -26, tailWave: 0.8,
};

const POSES: Record<Pose, Partial<Rig>> = {
  sit: SIT,
  walk: { headX: 49, headY: -95, yaw: 0.68, tailA: 128, tailB: -10, tailC: 20 },
  run: {
    hipY: -47, chestY: -48, chestX: 31, hipX: -37, headX: 60, headY: -80, yaw: 0.8, pitch: -0.05, ears: -0.35, eyes: 1.05, pupil: 0.85,
    midR: 21, tailA: 172, tailB: -7, tailC: 6, foot: 25,
  },
  jump: {
    hipX: -36, hipY: -44, chestX: 24, chestY: -60, headX: 48, headY: -98, midR: 20.5, yaw: 0.75, pitch: -0.25, ears: 0.1, eyes: 1.1, pupil: 0.9,
    fnX: 68, fnY: -40, ffX: 78, ffY: -52, hnX: -68, hnY: -10, hfX: -60, hfY: -4, foot: 70, wrist: -8, rot: -14, lift: 12, shadow: 0,
    tailA: 165, tailB: 8, tailC: -14, tailWave: 0.5,
  },
  fall: {
    hipX: -30, hipY: -60, chestX: 26, chestY: -52, midY: -7, headX: 46, headY: -86, headRot: -4, yaw: 0.5, pitch: 0.45, ears: 0.9, eyes: 1.25, pupil: 1,
    mouth: 0.4, fnX: 54, fnY: -8, ffX: 66, ffY: -20, hnX: -60, hnY: -14, hfX: -44, hfY: -6, foot: 34, toe: 40, wrist: 20, rot: 6, lift: 12, shadow: 0,
    tailA: 112, tailB: -14, tailC: 26, tailWave: 2.4,
  },
  sleep: {
    hipX: -24, hipY: -29, hipR: 29.5, midY: -4, midR: 32, chestX: 16, chestY: -26, chestR: 26,
    headX: 34, headY: -31, headRot: 10, yaw: 0.2, pitch: 0.5, ears: -0.2, eyes: 0, smile: -1,
    fnX: 26, fnY: -4, ffX: 32, ffY: -4, hnX: 0, hnY: -2, hfX: 4, hfY: -2, foot: 90, haunch: 27, tuck: 1,
    tailA: 286, tailB: 30, tailC: -22, tailWave: 0.12,
  },
  loaf: {
    hipX: -26, hipY: -28, hipR: 28.5, midY: -3, midR: 31, chestX: 20, chestY: -29, chestR: 27,
    headX: 30, headY: -74, yaw: 0.3, pitch: 0.05, ears: 0.1, eyes: 0.74,
    fnX: 32, fnY: 0, ffX: 42, ffY: -1, hnX: -2, hnY: -1, hfX: 2, hfY: -1, foot: 90, haunch: 25, tuck: 1,
    tailA: 286, tailB: 30, tailC: -20, tailWave: 0.2,
  },
  stretch: {
    hipX: -32, hipY: -58, hipR: 23, midY: 8, midR: 19.5, chestX: 24, chestY: -28, chestR: 22,
    headX: 56, headY: -52, headRot: -8, yaw: 0.6, pitch: -0.3, ears: -0.55, eyes: 0, smile: 0.8, mouth: 1, tongue: 0.7,
    fnX: 72, fnY: 0, ffX: 82, ffY: 0, hnX: -36, hfX: -25, wrist: 0, foot: 10,
    tailA: 96, tailB: -6, tailC: 22, tailWave: 0.6,
  },
  groom: {
    ...SIT, headX: 22, headY: -99, headRot: 14, yaw: 0.5, pitch: 0.4, ears: 0, eyes: 0, smile: 1, tongue: 1, mouth: 0.25,
    fnX: 47, fnY: -54, wrist: -138,
  },
  alert: {
    ...SIT, chestX: 7, chestY: -69, chestR: 20.5, headX: 14, headY: -118, yaw: 0.55, pitch: -0.12, ears: 1, eyes: 1.2, pupil: 1,
    fnX: 27, fnY: -20, wrist: 50, tailA: 175, tailB: -26, tailC: 10, tailWave: 0.5,
  },
  happy: {
    ...SIT, chestX: 8, headX: 15, headY: -112, headRot: -7, yaw: 0.2, pitch: -0.18, ears: 0.05, eyes: 0, smile: 1, blush: 1, mouth: 0.3,
    tailA: 176, tailB: -30, tailC: 22, tailWave: 1.6,
  },
  hang: {
    hipX: -15, hipY: -54, hipR: 24.5, midY: 2, midR: 23, chestX: 4, chestY: -90, chestR: 21, headX: 12, headY: -130, headRot: 0,
    yaw: 0.25, pitch: 0.15, ears: -0.2, eyes: 1.15, pupil: 0.9,
    fnX: 34, fnY: -56, ffX: 44, ffY: -64, hnX: 9, hnY: -14, hfX: 22, hfY: -22, foot: 38, toe: 42, wrist: 58, haunch: 21, shadow: 0, pivot: -112,
    tailA: 240, tailB: 26, tailC: 48, tailWave: 1.1,
  },
};

const WRAPPED: readonly Pose[] = ['sleep', 'loaf', 'hang'];

/** The rig of a pose for one body plan. */
export const poseRig = (pose: Pose, build: Build): Rig => ({
  ...STAND, ...POSES[pose], ...(WRAPPED.includes(pose) ? {} : build.carry), ...build.poses?.[pose],
});
