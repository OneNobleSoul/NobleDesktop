import { describe, expect, it, vi } from 'vitest';
import { IconCache } from './appIcons';

describe('IconCache', () => {
  it('asks once per target, whatever the spelling', async () => {
    const load = vi.fn(async (t: string) => `icon of ${t}`);
    const cache = new IconCache(load);
    const [a, b] = await Promise.all([cache.get('C:\\App.exe'), cache.get('c:\\app.EXE')]);
    expect(a).toBe('icon of C:\\App.exe');
    expect(b).toBe(a);
    expect(load).toHaveBeenCalledTimes(1);
  });
  it('tries again after an error', async () => {
    const load = vi.fn().mockRejectedValueOnce(new Error('busy')).mockResolvedValue('icon');
    const cache = new IconCache(load);
    expect(await cache.get('a')).toBe('');
    expect(await cache.get('a')).toBe('icon');
  });
  it('keeps the newer request when an older one for the same program fails late', async () => {
    let fail!: (e: Error) => void;
    const slow = new Promise<string>((_, reject) => (fail = reject));
    const load = vi.fn(async (t: string) => t).mockReturnValueOnce(slow);
    const cache = new IconCache(load);
    const old = cache.get('a');
    for (let i = 0; i < 240; i++) void cache.get(`app${i}`);
    expect(await cache.get('a')).toBe('a');
    fail(new Error('busy'));
    expect(await old).toBe('');
    load.mockClear();
    expect(await cache.get('a')).toBe('a');
    expect(load).not.toHaveBeenCalled();
  });
  it('drops the least recently used entry', async () => {
    const load = vi.fn(async (t: string) => t);
    const cache = new IconCache(load);
    for (let i = 0; i < 240; i++) await cache.get(`app${i}`);
    await cache.get('app0');
    await cache.get('new');
    load.mockClear();
    await cache.get('app0');
    expect(load).not.toHaveBeenCalled();
    await cache.get('app1');
    expect(load).toHaveBeenCalledTimes(1);
  });
  it('does not ask for an empty target', async () => {
    const load = vi.fn(async () => 'x');
    expect(await new IconCache(load).get('')).toBe('');
    expect(load).not.toHaveBeenCalled();
  });
});
