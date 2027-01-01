import { fileUrl } from '../../mini/files';

/** Wide enough for a card on a sharp screen. */
export const THUMB_WIDTH = 480;

const thumbs = new Map<string, Promise<string>>();
let queue: Promise<unknown> = Promise.resolve();

async function shrink(path: string): Promise<string> {
  const image = new Image();
  image.crossOrigin = 'anonymous';
  image.src = await fileUrl(path);
  await image.decode();
  const scale = Math.min(1, THUMB_WIDTH / image.naturalWidth);
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(image.naturalWidth * scale));
  canvas.height = Math.max(1, Math.round(image.naturalHeight * scale));
  canvas.getContext('2d')?.drawImage(image, 0, 0, canvas.width, canvas.height);
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/webp', 0.85));
  if (!blob) throw new Error('the picture cannot be read');
  return URL.createObjectURL(blob);
}

/** Small version of a picture. A photo takes a lot of memory while it is read, so only one is read at a time. */
export function thumb(path: string): Promise<string> {
  let job = thumbs.get(path);
  if (!job) {
    job = queue.then(() => shrink(path));
    queue = job.catch(() => thumbs.delete(path));
    thumbs.set(path, job);
  }
  return job;
}
