import { describe, expect, it } from 'vitest';
import { SKIN_IDS, skinDef, skins, type Pose } from '../skins';
import { buildFor } from './builds';
import { Artist, Frame } from './frame';
import { cycle, stride } from './gait';
import { Motion, type MotionInput } from './motion';
import { PixelArtist, PixelFrame } from './pixel';
import { poseRig } from './poses';
import { RIG_KEYS } from './rig';

const POSES: Pose[] = ['sit', 'walk', 'run', 'jump', 'fall', 'sleep', 'loaf', 'stretch', 'groom', 'alert', 'happy', 'hang'];
const input = (pose: Pose, more: Partial<MotionInput> = {}): MotionInput => ({ pose, tilt: 0, squash: 0, side: 1, nod: false, gazeX: 0, gazeY: 0, ...more });

describe('skins', () => {
  it('has a name in both languages for every id', () => {
    expect(skins.map((s) => s.id)).toEqual([...SKIN_IDS]);
    for (const s of skins) expect(typeof s.name === 'object' && s.name.de.length > 2 && s.name.en.length > 2).toBe(true);
  });
  it('falls back for unknown ids', () => expect(skinDef('nope').id).toBe('midnight'));
});

describe('drawing', () => {
  it('gives finite numbers for every skin and pose', () => {
    for (const skin of skins) {
      const build = buildFor(skin);
      const artist = new Artist(build, skin.coat);
      for (const pose of POSES) {
        const motion = new Motion(build, pose, () => 0.4);
        motion.step(0.03, input(pose));
        const f = artist.draw(motion.rig, motion.sway, 0.5, -0.5, new Frame());
        const all = Object.values(f).flat().join(' ');
        expect(all, `${skin.id} ${pose}`).not.toMatch(/NaN|Infinity|undefined/);
      }
    }
  });

  it('keeps every pose inside a sensible box', () => {
    for (const skin of skins) {
      const rig = (pose: Pose) => poseRig(pose, buildFor(skin));
      for (const pose of POSES) {
        const r = rig(pose);
        expect(r.headY - buildFor(skin).headH, `${skin.id} ${pose}`).toBeGreaterThan(-175);
        expect(Math.abs(r.headX)).toBeLessThan(75);
      }
    }
  });

  it('makes all poses different', () => {
    const seen = new Set(POSES.map((p) => JSON.stringify(poseRig(p, buildFor(skinDef('midnight'))))));
    expect(seen.size).toBe(POSES.length);
  });

  it('fills the pixel grid', () => {
    const skin = skinDef('pixel');
    const build = buildFor(skin);
    const f = new PixelArtist(build, skin.coat).draw(poseRig('sit', build), 0, 0, new PixelFrame());
    expect(f.d[0]).toBe('');
    expect(f.d[1]!.length).toBeGreaterThan(100);
    expect(f.d[2]!.length).toBeGreaterThan(100);
  });
});

describe('gait', () => {
  it('moves the paw back at the speed of the ground', () => {
    const reach = 15;
    const ground = 0.6;
    const a = cycle(0.1, reach, ground, 9).x;
    const b = cycle(0.2, reach, ground, 9).x;
    expect(a - b).toBeCloseTo(0.1 * stride(false, false));
  });
  it('lifts the paw only on the way forward', () => {
    expect(cycle(0.3, 15, 0.6, 9).y).toBe(0);
    expect(cycle(0.8, 15, 0.6, 9).y).toBeCloseTo(-9);
  });
  it('joins its ends', () => {
    expect(cycle(0.9999, 15, 0.6, 9).x).toBeCloseTo(cycle(1, 15, 0.6, 9).x, 1);
  });
});

describe('motion', () => {
  const build = buildFor(skinDef('ginger'));

  it('settles in the new pose', () => {
    const m = new Motion(build, 'sit', () => 0.5);
    m.step(0.016, input('loaf'));
    expect(m.wait).toBe(0);
    for (let i = 0; i < 240; i++) m.step(0.016, input('loaf'));
    expect(m.rig.headY).toBeCloseTo(poseRig('loaf', build).headY, -0.5);
    expect(m.wait).toBeGreaterThan(0);
  });

  it('rests at a low rate and asks for all frames while it runs', () => {
    const m = new Motion(build, 'sleep', () => 0.5);
    m.step(0.1, input('sleep'));
    expect(m.wait).toBeGreaterThanOrEqual(100);
    m.step(0.1, input('run'));
    expect(m.wait).toBe(0);
  });

  it('blinks and opens the eyes again', () => {
    const m = new Motion(build, 'sit', () => 0.5);
    let closed = false;
    for (let i = 0; i < 400; i++) {
      m.step(0.016, input('sit'));
      closed ||= m.rig.eyes < 0.2;
    }
    expect(closed).toBe(true);
    expect(RIG_KEYS.every((k) => Number.isFinite(m.rig[k]))).toBe(true);
  });

  it('stands still on four legs without travel', () => {
    const m = new Motion(build, 'walk', () => 0.5);
    for (let i = 0; i < 120; i++) m.step(0.016, input('walk', { travel: 0 }));
    expect(m.rig.fnY).toBeCloseTo(0, 1);
    expect(m.rig.hnY).toBeCloseTo(0, 1);
  });
});
