// The head is drawn from the front and turned by moving its layers against each other:
// the nose travels furthest, the forehead less, the ears stay behind.
import type { Build } from './builds';
import { Chain, closed, num, outline } from './path';
import type { Rig } from './rig';

const two = (n: number): number => Math.round(n * 100) / 100;

export class FaceFrame {
  headT = ''; head = ''; snout = '';
  faceT = ''; crownT = ''; tuftLT = ''; tuftRT = '';
  earLT = ''; earRT = '';
  /** Left and right as seen by the viewer. */
  eyeLT = ''; eyeRT = ''; eye = ''; lid = '';
  open = true;
  pupilX = 0; pupilY = 0; pupilW = 0; pupilH = 0;
  noseT = ''; whiskerT = '';
  mouth = 0; tongue = 0; blush = 0;
}

export class FaceArtist {
  private readonly skull: Float64Array;
  private readonly muzzle = new Chain(3);

  constructor(private readonly b: Build) {
    this.skull = new Float64Array((b.head.length - 2) * 2);
  }

  draw(r: Readonly<Rig>, gazeX: number, gazeY: number, f: FaceFrame): void {
    const b = this.b;
    const yaw = Math.max(-1, Math.min(1, r.yaw + gazeX * 0.16));
    const pitch = Math.max(-1, Math.min(1, r.pitch + gazeY * 0.14));
    const dx = yaw * b.headW * 0.38;
    const dy = pitch * b.headH * 0.3;
    const wide = 1 - Math.abs(yaw) * 0.1;

    f.headT = `translate(${num(r.headX)} ${num(r.headY)}) rotate(${num(r.headRot)})`;
    f.head = this.outline(yaw, pitch);
    f.faceT = `translate(${num(dx)} ${num(dy)}) scale(${two(wide)} 1)`;
    f.crownT = `translate(${num(dx * 0.45)} ${num(dy * 0.6)}) scale(${two(wide)} 1)`;
    f.tuftLT = `translate(${num(-b.headW * 0.88 * (1 + Math.min(0, yaw) * 0.1) + yaw * 1.5)} ${num(b.headH * 0.38)}) scale(-1 1)`;
    f.tuftRT = `translate(${num(b.headW * 0.88 * (1 - Math.max(0, yaw) * 0.1) + yaw * 1.5)} ${num(b.headH * 0.38)})`;

    const s = b.snout;
    if (s.len > 0) {
      const tipX = dx * 1.25 + yaw * s.len;
      const tipY = s.y + dy * 1.4;
      this.muzzle.clear().add(dx * 0.7, s.y - 3 + dy, s.r0).add((dx * 0.7 + tipX) / 2, s.y - 1.5 + dy * 1.2, (s.r0 + s.r1) / 2).add(tipX, tipY, s.r1);
      f.snout = outline(this.muzzle);
      f.noseT = `translate(${num(tipX + yaw * s.r1 * 0.35)} ${num(tipY - s.r1 * 0.5)}) scale(${b.nose.scale})`;
    } else {
      f.noseT = `translate(${num(dx * 1.36)} ${num(dy * 1.35 + b.nose.y)}) scale(${b.nose.scale})`;
    }
    f.whiskerT = `scale(${two(b.whiskers / b.nose.scale)} ${two(1 / b.nose.scale)})`;
    this.eyes(r, dx, dy, yaw, wide, f);
    f.pupilX = num(gazeX * b.eye.rx * 0.3);
    f.pupilY = num(gazeY * b.eye.ry * 0.25);
    f.pupilW = num(b.eye.rx * Math.min(0.86, (0.24 + r.pupil * 0.44) * b.eye.pupil));
    f.pupilH = num(b.eye.ry * Math.min(0.9, 0.8 * b.eye.pupil));
    f.mouth = num(r.mouth);
    f.tongue = num(r.tongue);
    f.blush = num(r.blush);

    const ear = b.ear;
    const flat = r.ears < 0 ? -r.ears * ear.fold : -r.ears * 9;
    const back = ear.sweep && r.ears < 0;
    const y = num(ear.y + Math.max(0, -r.ears) * (back ? 2 : 5) - pitch * 3);
    f.earLT = `translate(${num(-ear.x - yaw)} ${y}) rotate(${num(-ear.lean - flat + r.earL)}) scale(${two(Math.max(0, -yaw) * 0.3 - 1)} 1)`;
    f.earRT = `translate(${num(ear.x - yaw * 5)} ${y}) rotate(${num(ear.lean + (back ? -flat * 0.86 : flat) + r.earR)}) scale(${two(1 - Math.max(0, yaw) * 0.3)} 1)`;
  }

  /** The far cheek gets shorter when the head turns, the chin follows the muzzle. */
  private outline(yaw: number, pitch: number): string {
    const h = this.b.head;
    const half = h.length / 2;
    const last = this.skull.length / 2;
    for (let i = 0; i < half; i++) {
      const x = h[i * 2]!;
      const y = h[i * 2 + 1]! + pitch * 1.5;
      const shift = yaw * (Math.max(0, y / this.b.headH) * 5.5 - 1);
      this.skull[i * 2] = x * (1 - Math.max(0, yaw) * 0.1) + shift;
      this.skull[i * 2 + 1] = y;
      if (i > 0 && i < half - 1) {
        this.skull[(last - i) * 2] = -x * (1 + Math.min(0, yaw) * 0.1) + shift;
        this.skull[(last - i) * 2 + 1] = y;
      }
    }
    return closed(this.skull);
  }

  private eyes(r: Readonly<Rig>, dx: number, dy: number, yaw: number, wide: number, f: FaceFrame): void {
    const e = this.b.eye;
    const left = 1 - Math.max(0, -yaw) * 0.26;
    const right = 1 - Math.max(0, yaw) * 0.26;
    f.eyeLT = `translate(${num(dx - e.x * wide * (0.6 + left * 0.4))} ${num(dy + e.y)}) rotate(${e.slant}) scale(${two(left)} 1)`;
    f.eyeRT = `translate(${num(dx + e.x * wide * (0.6 + right * 0.4))} ${num(dy + e.y)}) rotate(${-e.slant}) scale(${two(right)} 1)`;
    f.open = r.eyes > 0.14;
    if (f.open) {
      const up = num(e.ry * r.eyes * 1.3);
      const low = num(e.ry * Math.min(1, 0.55 + r.eyes * 0.45) * 1.22);
      const cx = num(e.rx * (1 - e.almond * 0.5));
      f.lid = `M${-e.rx} 0C${-cx} ${-up} ${cx} ${-up} ${e.rx} 0`;
      f.eye = `${f.lid}C${cx} ${low} ${-cx} ${low} ${-e.rx} 0Z`;
    } else {
      const bow = (Math.abs(r.smile) < 0.1 ? -0.4 : r.smile) * e.ry * 0.95;
      f.lid = `M${-e.rx} ${num(bow * 0.4)}Q0 ${num(-bow)} ${e.rx} ${num(bow * 0.4)}`;
    }
  }
}
