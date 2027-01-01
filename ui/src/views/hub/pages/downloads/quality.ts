import type { DownloadInfo, DownloadQuality } from '$lib/types';

const STEPS = ['2160', '1440', '1080', '720'] as const;

/** Quality to choose from. `height` is what it means for this video, 0 when nobody knows. */
export interface Choice { quality: DownloadQuality; height: number }

/** Every choice leads to a different file. Without ffmpeg only ready-made files can be loaded, and nobody knows which. */
export function choices(info: DownloadInfo, ffmpeg: boolean): Choice[] {
  const sound: Choice = { quality: 'audio', height: 0 };
  if (info.audioOnly) return [sound];
  const [best] = info.heights;
  if (!ffmpeg || !best) return [{ quality: 'best', height: 0 }, sound];
  const list: Choice[] = [{ quality: 'best', height: best }];
  for (const step of STEPS) {
    const height = info.heights.find((h) => h <= +step);
    if (height && height < list.at(-1)!.height) list.push({ quality: step, height });
  }
  return [...list, sound];
}

/** True when the video has to be converted, so that editing programs can open it. */
export const converts = (info: DownloadInfo, choice: Choice, compatible: boolean): boolean =>
  compatible && choice.height > 0 && !info.h264Heights.includes(choice.height);

/** The highest quality that is ready right after the download. */
export function suggested(info: DownloadInfo, list: Choice[], compatible: boolean): Choice {
  const ready = list.find((choice) => choice.quality !== 'audio' && !converts(info, choice, compatible));
  // Nobody wants a tiny picture just because it is ready sooner.
  return ready && (ready.height === 0 || ready.height >= Math.min(720, list[0]!.height)) ? ready : list[0]!;
}
