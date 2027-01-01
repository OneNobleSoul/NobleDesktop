import { describe, expect, it } from 'vitest';
import { SKIN_IDS, skinDef, skins, type Pose } from '../skins';
import type { Coat } from '../coats';
import { buildFor, type Build } from './builds';
import { Artist, Frame } from './frame';
import { cycle, stride } from './gait';
import { Motion, type MotionInput } from './motion';
import { PixelArtist, PixelFrame } from './pixel';
import { mouthAt, PAW_REACH, poseRig } from './poses';
import { RIG_KEYS, type Rig } from './rig';

const POSES: Pose[] = ['sit', 'walk', 'run', 'jump', 'fall', 'sleep', 'loaf', 'stretch', 'groom', 'alert', 'happy', 'hang', 'eat', 'bat', 'roll', 'yawn', 'scratch'];
const input = (pose: Pose, more: Partial<MotionInput> = {}): MotionInput => ({ pose, tilt: 0, squash: 0, side: 1, nod: false, gazeX: 0, gazeY: 0, ...more });

describe('skins', () => {
  it('has a name in both languages for every id', () => {
    expect(skins.map((s) => s.id)).toEqual([...SKIN_IDS]);
    for (const s of skins) expect(typeof s.name === 'object' && s.name.de.length > 2 && s.name.en.length > 2).toBe(true);
  });
  it('falls back for unknown ids', () => expect(skinDef('nope').id).toBe('midnight'));
});

const posed = (build: Build, coat: Coat, rig: Rig): Artist => {
  const artist = new Artist(build, coat);
  artist.pose(rig, 0);
  return artist;
};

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
    const artist = new PixelArtist(build, skin.coat);
    for (const pose of POSES) {
      const f = artist.draw(poseRig(pose, build), 0, 0, new PixelFrame());
      expect(f.d[0]).toBe('');
      expect(f.d[1]!.length, pose).toBeGreaterThan(100);
      expect(f.d[2]!.length, pose).toBeGreaterThan(100);
    }
  });

  it('puts food at the mouth and toys at the paw', () => {
    for (const skin of skins) {
      const build = buildFor(skin);
      const mouth = mouthAt(build);
      expect(mouth.x, skin.id).toBeGreaterThan(55);
      expect(mouth.x, skin.id).toBeLessThan(76);
      expect(Math.abs(mouth.y + 12), skin.id).toBeLessThan(5);
      const { armN } = posed(build, skin.coat, poseRig('bat', build));
      expect(Math.hypot(armN.x[3]! - PAW_REACH.x, armN.y[3]! - PAW_REACH.y), skin.id).toBeLessThan(6);
    }
  });

  it('gives a limb in front of the head a contour and keeps its marks', () => {
    const { coat } = skinDef('ginger');
    const build = buildFor(skinDef('ginger'));
    const draw = (pose: Pose) => new Artist(build, coat).draw(poseRig(pose, build), 0, 0, 0, new Frame());
    expect(draw('groom')).toMatchObject({ armOver: true, legOver: false, thigh: '', legBands: '' });
    expect(draw('groom').armEdge).not.toBe('');
    const scratch = draw('scratch');
    expect(scratch).toMatchObject({ armOver: false, armEdge: '', legOver: true });
    for (const d of [scratch.thigh, scratch.legToes, scratch.legBands]) expect(d).not.toBe('');
  });

  it('opens the chin for an open mouth and for nothing else', () => {
    const { coat } = skinDef('shiba');
    const build = buildFor(skinDef('shiba'));
    const head = (mouth: number) => new Artist(build, coat).draw({ ...poseRig('eat', build), mouth }, 0, 0, 0, new Frame()).head;
    expect(head(0.1)).toBe(head(0));
    expect(head(0.8)).not.toBe(head(0));
  });

  it('lies on its back with the paws in the air', () => {
    for (const skin of skins) {
      const build = buildFor(skin);
      const { spine, armN, legN } = posed(build, skin.coat, poseRig('roll', build));
      for (const i of [0, 1, 2]) expect(Math.abs(spine.y[i]! + spine.r[i]!), skin.id).toBeLessThan(6);
      expect(Math.max(armN.y[3]!, legN.y[4]!), skin.id).toBeLessThan(Math.min(spine.y[0]!, spine.y[2]!) - 20);
    }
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

describe('habits', () => {
  const skin = skinDef('ginger');
  const build = buildFor(skin);
  /** One number of the rig over some seconds in a pose, 60 times a second. */
  const record = (pose: Pose, seconds: number, read: (r: Rig) => number): number[] => {
    const m = new Motion(build, 'sit', () => 0.5);
    for (let i = 0; i < 40; i++) m.step(1 / 60, input(pose));
    return Array.from({ length: seconds * 60 }, () => {
      m.step(1 / 60, input(pose));
      return read(m.rig);
    });
  };
  const turns = (list: number[]): number => list.filter((v, i) => i > 1 && (v - list[i - 1]!) * (list[i - 1]! - list[i - 2]!) < 0).length;
  const span = (list: number[]): number => Math.max(...list) - Math.min(...list);

  it('chews with the mouth close to the ground', () => {
    const mouth = record('eat', 2, (r) => r.mouth);
    expect(Math.min(...mouth)).toBeLessThan(0.1);
    expect(Math.max(...mouth)).toBeGreaterThan(0.4);
    expect(span(record('eat', 3, (r) => r.headY))).toBeLessThan(8);
  });

  it('strikes two or three times a second', () => {
    const paw = record('bat', 2, (r) => r.fnY);
    expect(span(paw)).toBeGreaterThan(20);
    const hits = paw.filter((y, i) => i > 0 && y > -48 && paw[i - 1]! <= -48).length;
    expect(hits).toBeGreaterThanOrEqual(4);
    expect(hits).toBeLessThanOrEqual(6);
  });

  it('wriggles on its back', () => {
    expect(span(record('roll', 2, (r) => r.headRot))).toBeGreaterThan(15);
    expect(span(record('roll', 2, (r) => r.hnY))).toBeGreaterThan(6);
  });

  it('opens the mouth once for a yawn and closes it within two seconds', () => {
    const m = new Motion(build, 'sit', () => 0.5);
    const mouth = Array.from({ length: 180 }, () => {
      m.step(1 / 60, input('yawn'));
      return m.rig.mouth;
    });
    expect(Math.max(...mouth)).toBeGreaterThan(1.8);
    expect(Math.max(...mouth.slice(0, 6), ...mouth.slice(120))).toBeLessThan(0.1);
    expect(m.rig.eyes).toBeGreaterThan(0.3);
  });

  it('keeps the mouth closed when it lies down after a yawn', () => {
    const m = new Motion(build, 'sit', () => 0.5);
    for (let i = 0; i < 120; i++) m.step(1 / 60, input('yawn'));
    for (let i = 0; i < 60; i++) {
      m.step(1 / 60, input('sleep'));
      expect(m.rig.mouth).toBeLessThan(0.1);
    }
  });

  it('scratches about six times a second', () => {
    const paw = record('scratch', 2, (r) => r.hnY);
    expect(span(paw)).toBeGreaterThan(8);
    expect(turns(paw) / 4).toBeGreaterThan(5);
    expect(turns(paw) / 4).toBeLessThan(7);
  });

  it('asks for enough pictures', () => {
    for (const pose of ['eat', 'bat', 'roll', 'yawn', 'scratch'] as const) {
      const m = new Motion(build, pose, () => 0.5);
      for (let i = 0; i < 60; i++) m.step(1 / 60, input(pose));
      expect(m.wait, pose).toBeLessThanOrEqual(32);
    }
  });

  it('rolls over without falling apart', () => {
    const artist = new Artist(build, skin.coat);
    for (const from of ['sit', 'loaf', 'sleep', 'walk'] as const) {
      for (const [a, b] of [[from, 'roll'], ['roll', from]] as const) {
        const m = new Motion(build, a, () => 0.5);
        for (let i = 0; i < 40; i++) {
          m.step(1 / 60, input(b));
          artist.pose(m.rig, 0);
          expect(Math.hypot(m.rig.chestX - m.rig.hipX, m.rig.chestY - m.rig.hipY), `${a} ${b}`).toBeGreaterThan(32);
          for (const limb of [artist.legN, artist.legF, artist.armN, artist.armF]) {
            for (let k = 0; k < limb.n; k++) expect(limb.y[k]! + limb.r[k]! - m.rig.lift, `${a} ${b}`).toBeLessThan(14);
          }
        }
      }
    }
  });
});
