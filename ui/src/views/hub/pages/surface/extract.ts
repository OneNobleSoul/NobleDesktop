import { fileUrl } from '../../mini/files';
import { mainColors } from './color';

const EDGE = 96;

/** Reads the main colours of a local picture. */
export async function colorsOfImage(path: string): Promise<ReturnType<typeof mainColors>> {
  const img = new Image();
  img.crossOrigin = 'anonymous';
  img.src = await fileUrl(path);
  await img.decode();
  const scale = EDGE / Math.max(img.naturalWidth, img.naturalHeight);
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(img.naturalWidth * scale));
  canvas.height = Math.max(1, Math.round(img.naturalHeight * scale));
  const context = canvas.getContext('2d', { willReadFrequently: true });
  if (!context) throw new Error('2D canvas unavailable');
  context.drawImage(img, 0, 0, canvas.width, canvas.height);
  return mainColors(context.getImageData(0, 0, canvas.width, canvas.height).data);
}
