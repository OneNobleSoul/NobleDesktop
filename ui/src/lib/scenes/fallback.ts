import type { Palette } from '../types';

/** Quiet still for systems without WebGL2, painted with the 2D canvas. */
export function paintFallback(canvas: HTMLCanvasElement, p: Palette): void {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const { width: w, height: h } = canvas;
  const sky = ctx.createLinearGradient(0, 0, 0, h);
  sky.addColorStop(0, p.bg);
  sky.addColorStop(1, p.surface);
  ctx.fillStyle = sky;
  ctx.fillRect(0, 0, w, h);

  const glow = (x: number, y: number, r: number, color: string, alpha: number) => {
    const g = ctx.createRadialGradient(x * w, y * h, 0, x * w, y * h, r * w);
    g.addColorStop(0, color);
    g.addColorStop(1, `${color}00`);
    ctx.globalAlpha = alpha;
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);
  };
  glow(0.74, 0.62, 0.42, p.accent2, 0.45);
  glow(0.9, 0.78, 0.3, p.accent, 0.4);

  // Three rolling hills, each a little closer and stronger than the one behind it.
  const hills = [[0.66, 0.05, 1.3, p.accent2, 0.25], [0.77, 0.045, 2.1, p.accent, 0.22], [0.88, 0.04, 1.7, p.bg, 0.85]] as const;
  for (const [base, height, waves, color, alpha] of hills) {
    ctx.globalAlpha = alpha;
    ctx.fillStyle = color;
    ctx.beginPath();
    ctx.moveTo(0, h);
    for (let i = 0; i <= 48; i++) {
      const x = i / 48;
      ctx.lineTo(x * w, (base + Math.sin(x * waves * 6.283 + base * 9) * height) * h);
    }
    ctx.lineTo(w, h);
    ctx.fill();
  }
  ctx.globalAlpha = 1;
}
