import { app } from '../../state/app.svelte';

const canvas = typeof document === 'undefined' ? null : document.createElement('canvas');

/**
 * Attachment that measures `sample` in the font of the element and stores its width in em as
 * `--em`. CSS then picks the largest size that fits, without measuring on every resize.
 */
export const fit = (sample: string) => (el: HTMLElement): (() => void) => {
  let current = true;
  const measure = () => {
    const context = current ? canvas?.getContext('2d') : null;
    if (!context) return;
    const style = getComputedStyle(el);
    context.font = `${style.fontWeight} 100px ${style.fontFamily}`;
    const spacing = (parseFloat(style.letterSpacing) || 0) / (parseFloat(style.fontSize) || 1);
    el.style.setProperty('--em', (context.measureText(sample).width / 100 + spacing * sample.length + 0.04).toFixed(3));
  };
  measure();
  // Read here so a new font measures again. The variables of the theme change a moment later.
  void app.settings.appearance.surface.font;
  void Promise.resolve().then(async () => {
    if (!current || !document.fonts) return;
    const style = getComputedStyle(el);
    await document.fonts.load(`${style.fontWeight} 100px ${style.fontFamily}`, sample).catch(() => []);
    measure();
  });
  return () => (current = false);
};
