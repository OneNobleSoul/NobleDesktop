// Petals, leaves and paper scraps, each with a front and a back side.
import { BLACK, mixRgb, rgba, toRgb, WHITE, type Rgb } from '../glass/color';
import { TAU } from './math';
import { sprite, tinted, type Sprite } from './sprites';

export interface Paper {
  front: Sprite;
  back: Sprite;
  /** Width divided by height. */
  ratio: number;
}

type Outline = (ctx: CanvasRenderingContext2D, w: number, h: number) => void;
const SIZE = 72;

function petal(light: Rgb, deep: Rgb): Sprite {
  return sprite(SIZE * 0.8, SIZE, (ctx, w, h) => {
    const g = ctx.createLinearGradient(0, 0, 0, h);
    g.addColorStop(0, rgba(light, 1));
    g.addColorStop(0.6, rgba(mixRgb(light, deep, 0.35), 1));
    g.addColorStop(1, rgba(deep, 1));
    ctx.fillStyle = g;
    // Heart shaped notch at the top, pointed at the base.
    ctx.beginPath();
    ctx.moveTo(w * 0.5, h * 0.17);
    ctx.bezierCurveTo(w * 0.56, h * 0.06, w * 0.7, h * 0.01, w * 0.78, h * 0.06);
    ctx.bezierCurveTo(w * 1.08, h * 0.28, w * 0.98, h * 0.68, w * 0.5, h * 0.98);
    ctx.bezierCurveTo(w * 0.02, h * 0.68, w * -0.08, h * 0.28, w * 0.22, h * 0.06);
    ctx.bezierCurveTo(w * 0.3, h * 0.01, w * 0.44, h * 0.06, w * 0.5, h * 0.17);
    ctx.fill();
    ctx.strokeStyle = rgba(deep, 0.4);
    ctx.lineWidth = 1.2;
    ctx.beginPath();
    for (const lean of [-0.16, 0, 0.16]) {
      ctx.moveTo(w * 0.5, h * 0.92);
      ctx.quadraticCurveTo(w * (0.5 + lean), h * 0.6, w * (0.5 + lean * 1.4), h * 0.32);
    }
    ctx.stroke();
  });
}

export function petalShapes(color: string): Paper[] {
  return [['#ffe3ec', '#f49dba'], ['#ffeff4', '#f7b6cb'], ['#ffd3e1', '#ec86a9']].map(([light, deep]) => {
    const l = tinted(light!, color, 0.06);
    const d = tinted(deep!, color, 0.1);
    return { front: petal(l, d), back: petal(mixRgb(l, d, 0.45), mixRgb(d, BLACK, 0.08)), ratio: 0.8 };
  });
}

const birch: Outline = (ctx, w, h) => {
  ctx.moveTo(w * 0.5, h * 0.02);
  ctx.bezierCurveTo(w * 0.86, h * 0.22, w * 1.06, h * 0.56, w * 0.5, h * 0.84);
  ctx.bezierCurveTo(w * -0.06, h * 0.56, w * 0.14, h * 0.22, w * 0.5, h * 0.02);
};

/** Tip and notch points of the right half as [angle from the top, radius]. */
const MAPLE: readonly (readonly [number, number])[] = [
  [0, 1], [0.17, 0.62], [0.36, 0.7], [0.42, 0.46], [0.95, 0.96], [1.12, 0.66], [1.4, 0.66], [1.5, 0.42], [2.15, 0.66], [2.55, 0.34], [TAU / 2, 0.3],
];

const maple: Outline = (ctx, w, h) => {
  const point = ([a, r]: readonly [number, number], side: number) => ctx.lineTo(w * 0.5 + side * Math.sin(a) * r * w * 0.5, h * 0.52 - Math.cos(a) * r * h * 0.5);
  for (const p of MAPLE) point(p, 1);
  for (const p of [...MAPLE].reverse()) point(p, -1);
};

/** Lobes of the right half from the tip down as [y, reach]. Between them the edge comes back in. */
const OAK: readonly (readonly [number, number])[] = [[0.17, 0.2], [0.37, 0.36], [0.57, 0.33], [0.74, 0.2]];

const oak: Outline = (ctx, w, h) => {
  const side = (dir: number, lobes: typeof OAK) => {
    for (const [y, reach] of lobes) {
      const step = dir * 0.1;
      ctx.bezierCurveTo(w * (0.5 + dir * reach * 1.25), h * (y - step), w * (0.5 + dir * reach * 1.25), h * (y + step), w * (0.5 + dir * reach * 0.52), h * (y + step));
    }
  };
  ctx.moveTo(w * 0.5, h * 0.04);
  side(1, OAK);
  ctx.lineTo(w * 0.5, h * 0.9);
  ctx.lineTo(w * 0.4, h * 0.84);
  side(-1, [...OAK].reverse());
};

function leaf(outline: Outline, color: Rgb, vein: Rgb): Sprite {
  return sprite(SIZE, SIZE, (ctx, w, h) => {
    const g = ctx.createLinearGradient(0, 0, w, h);
    g.addColorStop(0, rgba(mixRgb(color, WHITE, 0.14), 1));
    g.addColorStop(0.55, rgba(color, 1));
    g.addColorStop(1, rgba(mixRgb(color, BLACK, 0.2), 1));
    ctx.fillStyle = g;
    ctx.beginPath();
    outline(ctx, w, h);
    ctx.fill();
    ctx.strokeStyle = rgba(vein, 0.75);
    ctx.lineCap = 'round';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(w * 0.5, h * 0.16);
    ctx.quadraticCurveTo(w * 0.47, h * 0.7, w * 0.56, h * 0.98);
    for (const at of [0.3, 0.46, 0.62]) {
      for (const side of [-1, 1]) {
        ctx.moveTo(w * 0.49, h * (at + 0.12));
        ctx.lineTo(w * (0.5 + side * 0.2), h * at);
      }
    }
    ctx.stroke();
  });
}

export function leafShapes(): Paper[] {
  const kinds: [Outline, string][] = [
    [maple, '#c8452b'], [maple, '#e07b24'], [birch, '#e3ab32'], [birch, '#a9a243'], [oak, '#9c5a2c'], [oak, '#c9762f'],
  ];
  return kinds.map(([outline, hex]) => {
    const color = toRgb(hex);
    const pale = mixRgb(color, toRgb('#d9c08c'), 0.4);
    return { front: leaf(outline, color, mixRgb(color, BLACK, 0.35)), back: leaf(outline, pale, mixRgb(pale, BLACK, 0.25)), ratio: 1 };
  });
}

/** Four paper colours that go with the tint, plus a light one. */
export function confettiColors(color: string): Rgb[] {
  const base = toRgb(color);
  return [base, ...['#ffb84d', '#ff6f91', '#5bb8ff'].map((hex) => mixRgb(toRgb(hex), base, 0.18)), toRgb('#f4efe6')];
}

export function confettiPapers(color: string): Paper[] {
  const cuts: [number, Outline][] = [
    [0.58, (ctx, w, h) => ctx.rect(1, 1, w - 2, h - 2)],
    [1, (ctx, w, h) => ctx.arc(w / 2, h / 2, w / 2 - 1, 0, TAU)],
    [0.3, (ctx, w, h) => ctx.roundRect(1, 1, w - 2, h - 2, w / 2)],
  ];
  return confettiColors(color).flatMap((c) =>
    cuts.map(([ratio, cut]) => {
      const side = (fill: Rgb) =>
        sprite(Math.round(SIZE * ratio * 0.6), Math.round(SIZE * 0.6), (ctx, w, h) => {
          ctx.fillStyle = rgba(fill, 1);
          ctx.beginPath();
          cut(ctx, w, h);
          ctx.fill();
        });
      return { front: side(c), back: side(mixRgb(c, BLACK, 0.24)), ratio };
    }),
  );
}
