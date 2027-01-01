export interface Format { mimeType: string; extension: 'mp4' | 'webm' }

const MP4 = ['video/mp4;codecs=avc1.640033,mp4a.40.2', 'video/mp4;codecs=avc1.42E01F,mp4a.40.2', 'video/mp4;codecs=avc1.640033,opus', 'video/mp4'];
const WEBM = ['video/webm;codecs=vp9,opus', 'video/webm;codecs=vp8,opus', 'video/webm'];

/** MP4 plays everywhere. WebM is used where the system has no encoder for it. */
export function chooseFormat(supports: (mimeType: string) => boolean): Format | null {
  const mp4 = MP4.find(supports);
  if (mp4) return { mimeType: mp4, extension: 'mp4' };
  const webm = WEBM.find(supports);
  return webm ? { mimeType: webm, extension: 'webm' } : null;
}

/** Enough for readable text on the screen without huge files. */
export const bitrate = (width: number, height: number, fps: number): number =>
  Math.round(Math.min(40e6, Math.max(2.5e6, width * height * fps * 0.11)));

export function clockText(ms: number): string {
  const s = Math.floor(ms / 1000);
  const two = (n: number) => String(n).padStart(2, '0');
  const hours = Math.floor(s / 3600);
  return `${hours ? `${hours}:` : ''}${two(Math.floor(s / 60) % 60)}:${two(s % 60)}`;
}

/** Time without pauses. */
export class Stopwatch {
  private total = 0;
  private since: number | null = null;
  start(now: number): void {
    this.since ??= now;
  }
  pause(now: number): void {
    this.total = this.elapsed(now);
    this.since = null;
  }
  elapsed(now: number): number {
    return this.total + (this.since === null ? 0 : now - this.since);
  }
}
