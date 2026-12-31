import { describe, expect, it, vi } from 'vitest';
import { bitrate, chooseFormat, clockText, Stopwatch } from './formats';
import { ChunkWriter, toBase64, TooSlowError } from './writer';

const blob = (text: string) => new Blob([text]);

describe('formats', () => {
  it('prefers mp4 and falls back to webm', () => {
    expect(chooseFormat(() => true)?.extension).toBe('mp4');
    expect(chooseFormat((m) => m.startsWith('video/webm;codecs=vp8'))).toEqual({ mimeType: 'video/webm;codecs=vp8,opus', extension: 'webm' });
    expect(chooseFormat(() => false)).toBeNull();
  });
  it('scales the bitrate and keeps it in range', () => {
    expect(bitrate(1920, 1080, 30)).toBe(6842880);
    expect(bitrate(320, 200, 10)).toBe(2.5e6);
    expect(bitrate(7680, 4320, 60)).toBe(40e6);
  });
  it('writes times', () => {
    expect([clockText(0), clockText(65_400), clockText(3_723_000)]).toEqual(['00:00', '01:05', '1:02:03']);
  });
  it('leaves out pauses', () => {
    const watch = new Stopwatch();
    watch.start(1000);
    watch.pause(3000);
    expect(watch.elapsed(9000)).toBe(2000);
    watch.start(9000);
    watch.start(9500);
    expect(watch.elapsed(10_000)).toBe(3000);
  });
});

describe('ChunkWriter', () => {
  it('keeps the order, even when early chunks take longer', async () => {
    const seen: string[] = [];
    const writer = new ChunkWriter(async (chunk) => {
      const text = atob(await toBase64(chunk));
      await new Promise((r) => setTimeout(r, text === 'a' ? 20 : 1));
      seen.push(text);
    }, () => {});
    for (const text of ['a', 'b', '', 'c']) writer.push(blob(text));
    expect(await writer.finish()).toBeUndefined();
    expect(seen).toEqual(['a', 'b', 'c']);
    expect(writer.written).toBe(3);
  });
  it('stops after the first error and reports it once', async () => {
    const write = vi.fn(async () => {
      throw new Error('disk full');
    });
    const failed = vi.fn();
    const writer = new ChunkWriter(write, failed);
    writer.push(blob('a'));
    writer.push(blob('b'));
    expect(await writer.finish()).toBeInstanceOf(Error);
    writer.push(blob('c'));
    await writer.finish();
    expect(write).toHaveBeenCalledTimes(1);
    expect(writer.written).toBe(0);
    expect(failed).toHaveBeenCalledTimes(1);
  });
  it('gives up before the memory fills', () => {
    const failed = vi.fn();
    const writer = new ChunkWriter(() => new Promise(() => {}), failed);
    const big = { size: 100 * 1024 * 1024 } as Blob;
    writer.push(big);
    expect(failed).not.toHaveBeenCalled();
    writer.push(big);
    expect(failed.mock.calls[0]?.[0]).toBeInstanceOf(TooSlowError);
  });
});
