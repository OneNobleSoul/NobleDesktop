// Small repeating pictures for the materials, drawn once per window and shared through CSS variables on the root.
import { noise } from '../effects/noise';
import { rgba, WHITE, BLACK } from './color';

export type TextureName = 'grain' | 'fibre' | 'brushed' | 'carbon';
type Painter = (ctx: CanvasRenderingContext2D, size: number) => void;

/** Small generator with a fixed start, so a texture looks the same on every start. */
export function seeded(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), s | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Fine noise. It also hides the steps that dark gradients show with 8 bits per channel. */
const grain: Painter = (ctx, size) => {
  const next = seeded(7);
  const image = ctx.createImageData(size, size);
  for (let i = 0; i < image.data.length; i += 4) {
    image.data.fill(next() < 0.5 ? 0 : 255, i, i + 3);
    image.data[i + 3] = next() * 8;
  }
  ctx.putImageData(image, 0, 0);
};

/** Even pulp with fine fibres in all directions. Coarser spots would show that the tile repeats. */
const fibre: Painter = (ctx, size) => {
  const next = seeded(21);
  const image = ctx.createImageData(size, size);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const pulp = noise((x / size) * 48, (y / size) * 48, 48, 3) * 0.6 + noise((x / size) * 24, (y / size) * 24, 24, 5) * 0.4;
      const v = (pulp - 0.5) * 0.8 + (next() - 0.5) * 0.5;
      const i = (y * size + x) * 4;
      image.data.fill(v > 0 ? 255 : 0, i, i + 3);
      image.data[i + 3] = Math.abs(v) * 24;
    }
  }
  ctx.putImageData(image, 0, 0);
  ctx.lineWidth = 0.8;
  for (let n = 0; n < 130; n++) {
    ctx.strokeStyle = rgba(next() < 0.5 ? WHITE : BLACK, 0.015 + next() * 0.022);
    const x = next() * size;
    const y = next() * size;
    const a = next() * Math.PI;
    const length = 6 + next() * 16;
    const lean = (next() - 0.5) * 8;
    // Drawn on all sides, so a fibre that leaves the tile comes back on the other one.
    for (const ox of [-size, 0, size]) {
      for (const oy of [-size, 0, size]) {
        ctx.beginPath();
        ctx.moveTo(x + ox, y + oy);
        ctx.quadraticCurveTo(x + ox + Math.cos(a) * length * 0.5 + lean, y + oy + Math.sin(a) * length * 0.5, x + ox + Math.cos(a) * length, y + oy + Math.sin(a) * length);
        ctx.stroke();
      }
    }
  }
};

/** Long horizontal scratches. */
const brushed: Painter = (ctx, size) => {
  const next = seeded(5);
  for (let n = 0; n < size * 9; n++) {
    ctx.fillStyle = rgba(next() < 0.5 ? WHITE : BLACK, 0.006 + next() * 0.018);
    const x = next() * size;
    const y = Math.floor(next() * size);
    const length = size * (0.15 + next() * 0.7);
    ctx.fillRect(x, y, length, 1);
    ctx.fillRect(x - size, y, length, 1);
  }
};

/** Twill weave: every thread goes over two and under two, one step further in each row. */
const carbon: Painter = (ctx, size) => {
  const cell = size / 4;
  for (let row = 0; row < 4; row++) {
    for (let col = 0; col < 4; col++) {
      const weft = (row + col) % 4 < 2;
      const x = col * cell;
      const y = row * cell;
      const g = weft ? ctx.createLinearGradient(x, y, x, y + cell) : ctx.createLinearGradient(x, y, x + cell, y);
      g.addColorStop(0, rgba(BLACK, 0.3));
      g.addColorStop(0.5, rgba(WHITE, weft ? 0.07 : 0.015));
      g.addColorStop(1, rgba(BLACK, 0.3));
      ctx.fillStyle = g;
      ctx.fillRect(x, y, cell, cell);
    }
  }
};

const textures: Record<TextureName, { size: number; paint: Painter }> = {
  grain: { size: 96, paint: grain },
  fibre: { size: 192, paint: fibre },
  brushed: { size: 256, paint: brushed },
  carbon: { size: 16, paint: carbon },
};
const ready = new Set<TextureName>();

/** Makes `--glass-<name>` available in this window. */
export function provideTexture(name: TextureName): void {
  if (ready.has(name)) return;
  ready.add(name);
  const { size, paint } = textures[name];
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = size;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  paint(ctx, size);
  document.documentElement.style.setProperty(`--glass-${name}`, `url(${canvas.toDataURL()})`);
}
