import { flushSync, mount, unmount } from 'svelte';
import { describe, expect, it } from 'vitest';
import { BEDS, FACE_WEAR, HEAD_WEAR, NECK_WEAR, type Wear } from '../../types';
import Animal from '../Animal.svelte';
import Bed, { bedLift } from '../Bed.svelte';
import { buildFor } from '../rig/builds';
import { Artist, Frame } from '../rig/frame';
import { INK, pixelInks } from '../rig/inks';
import { Motion } from '../rig/motion';
import { paint } from '../rig/paint';
import { PixelArtist, PixelFrame } from '../rig/pixel';
import { poseRig } from '../rig/poses';
import { skinDef, skins, type Pose } from '../skins';

const POSES: Pose[] = ['sit', 'walk', 'run', 'jump', 'fall', 'sleep', 'loaf', 'stretch', 'groom', 'alert', 'happy', 'hang', 'eat', 'bat', 'roll', 'yawn', 'scratch'];
const BROKEN = /NaN|Infinity|undefined|\[object/;
/** Every piece at least once. */
const OUTFITS: Wear[] = HEAD_WEAR.map((head, i) => ({ head, face: FACE_WEAR[i % FACE_WEAR.length]!, neck: NECK_WEAR[i % NECK_WEAR.length]! }));

function drawn(component: typeof Animal | typeof Bed, props: object): string {
  const target = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  const view = mount(component as typeof Animal, { target, props: props as never });
  flushSync();
  const html = target.innerHTML;
  void unmount(view);
  return html;
}

describe('things to wear', () => {
  it('gives finite numbers for every piece, skin and pose', () => {
    skins.forEach((skin, n) => {
      const build = buildFor(skin);
      const artist = new Artist(build, skin.coat);
      const colors = paint(skin.coat);
      POSES.forEach((pose, i) => {
        const motion = new Motion(build, pose, () => 0.4);
        const f = artist.draw(motion.rig, 2, 0.4, -0.4, new Frame());
        const wear = OUTFITS[(i + n) % OUTFITS.length]!;
        expect(drawn(Animal, { f, coat: skin.coat, build, paint: colors, id: 'a', wear }), `${skin.id} ${pose} ${Object.values(wear).join()}`).not.toMatch(BROKEN);
      });
    });
  }, 20_000);

  it('draws every piece differently', () => {
    const skin = skinDef('ginger');
    const build = buildFor(skin);
    const f = new Artist(build, skin.coat).draw(poseRig('sit', build), 0, 0, 0, new Frame());
    const bare: Wear = { head: 'none', face: 'none', neck: 'none' };
    const all = [...HEAD_WEAR.map((head) => ({ ...bare, head })), ...FACE_WEAR.slice(1).map((face) => ({ ...bare, face })), ...NECK_WEAR.slice(1).map((neck) => ({ ...bare, neck }))];
    const seen = new Set(all.map((wear) => drawn(Animal, { f, coat: skin.coat, build, paint: paint(skin.coat), id: 'a', wear })));
    expect(seen.size).toBe(all.length);
  });

  it('keeps the neck on the animal and above the ground', () => {
    for (const skin of skins) {
      const build = buildFor(skin);
      const artist = new Artist(build, skin.coat);
      for (const pose of POSES) {
        const f = artist.draw(poseRig(pose, build), 0, 0, 0, new Frame());
        expect(f.neckShow, `${skin.id} ${pose}`).toBe(pose === 'sleep' ? 0 : 1);
        expect(Math.abs(f.throat)).toBeLessThanOrEqual(20);
        expect(f.room).toBeGreaterThan(8);
      }
    }
  });

  it('hangs down whatever the body does, and slides away from a paw at the mouth', () => {
    for (const skin of skins) {
      const build = buildFor(skin);
      const artist = new Artist(build, skin.coat);
      const neck = (pose: Pose) => {
        const f = artist.draw(poseRig(pose, build), 0, 0, 0, new Frame());
        return { throat: f.throat, angle: Number(/rotate\((.+?)\)/.exec(f.neckT)![1]) + f.swing };
      };
      for (const pose of ['sit', 'walk', 'eat', 'fall'] as const) expect(Math.abs(neck(pose).angle), `${skin.id} ${pose}`).toBeLessThan(25);
      expect(neck('groom').throat, skin.id).toBeLessThan(-8);
      expect(neck('bat').throat, skin.id).toBeGreaterThanOrEqual(0);
    }
  });
});

describe('the pixel cat', () => {
  const skin = skinDef('pixel');
  const build = buildFor(skin);
  const artist = new PixelArtist(build, skin.coat);
  const draw = (pose: Pose, wear?: Wear) => artist.draw(poseRig(pose, build), 0, 0, new PixelFrame(), wear).d;

  it('has a colour for every ink', () => expect(pixelInks(skin.coat)).toHaveLength(Object.keys(INK).length + 1));
  it('wears every piece in every pose', () => {
    for (const pose of POSES) {
      const plain = draw(pose).join();
      for (const wear of OUTFITS.slice(1)) {
        const d = draw(pose, wear).join();
        expect(d).not.toMatch(BROKEN);
        expect(d, `${pose} ${wear.head}`).not.toBe(plain);
      }
    }
  });
  it('looks the same with nothing on', () => expect(draw('sit', { head: 'none', face: 'none', neck: 'none' })).toEqual(draw('sit')));
});

describe('beds', () => {
  it('draws two layers', () => {
    for (const kind of BEDS) {
      const layers = (['back', 'front'] as const).map((layer) => drawn(Bed, { kind, size: 96, layer }));
      for (const html of layers) expect(html).not.toMatch(BROKEN);
      expect(layers[0] !== layers[1]).toBe(kind !== 'none');
    }
  });
  it('raises the animal only in a bed', () => expect(BEDS.filter((b) => bedLift(b) > 0)).toEqual(['cushion', 'basket', 'box']));
});
