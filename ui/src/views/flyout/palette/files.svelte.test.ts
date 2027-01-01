import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { FileHit, FileKind, ShelfItem } from '$lib/types';

const { call, shelf, toast, attempt, on } = vi.hoisted(() => ({
  call: vi.fn(),
  shelf: { list: vi.fn(), remove: vi.fn() },
  toast: vi.fn(),
  attempt: vi.fn(async (work: () => Promise<unknown>) => work().catch(() => undefined)),
  on: { enabled: true },
}));
vi.mock('$lib/ipc', () => ({ call, items: () => shelf, on: () => () => {} }));
vi.mock('$lib/components/toast.svelte', () => ({ toast, attempt }));
vi.mock('$lib/state/app.svelte', () => ({ enabled: () => on.enabled }));

const { FileSearch } = await import('./files.svelte');

const hit = (name: string, kind: FileKind = 'document'): FileHit => ({ name, path: `C:\\${name}`, kind, size: 1, modifiedAt: 0 });
const asked = () => call.mock.calls.filter(([name]) => name === 'files_search').map(([, args]) => args.query);

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  on.enabled = true;
  call.mockResolvedValue([]);
});
afterEach(() => void vi.useRealTimers());

describe('find', () => {
  it('asks once for a word typed quickly', async () => {
    const files = new FileSearch();
    for (const text of ['mo', 'moo', 'mood']) files.find(text, 'all');
    await vi.runAllTimersAsync();
    expect(asked()).toEqual(['mood']);
  });

  it('drops an answer that arrives after a newer question', async () => {
    const answers: ((hits: FileHit[]) => void)[] = [];
    call.mockImplementation(() => new Promise((done) => answers.push(done)));
    const files = new FileSearch();
    files.find('alt', 'all');
    await vi.advanceTimersByTimeAsync(50);
    files.find('neu', 'all');
    await vi.advanceTimersByTimeAsync(50);
    answers[1]!([hit('neu.pdf')]);
    answers[0]!([hit('alt.pdf')]);
    await files.settled();
    expect(files.hits.map((h) => h.name)).toEqual(['neu.pdf']);
  });

  it('does not ask for one letter, for a pasted text or when it is switched off', async () => {
    const files = new FileSearch();
    files.hits = [hit('a.pdf')];
    files.find('m', 'all');
    expect(files.hits).toEqual([]);
    files.find('m'.repeat(500), 'all');
    on.enabled = false;
    files.find('mood', 'all');
    await vi.runAllTimersAsync();
    expect(call).not.toHaveBeenCalled();
    await files.settled();
  });

  it('keeps folders out of the files', async () => {
    call.mockResolvedValue([hit('Mood', 'folder'), hit('mood.jpg', 'image')]);
    const files = new FileSearch();
    files.find('mood', 'files');
    await vi.runAllTimersAsync();
    expect(files.hits.map((h) => h.name)).toEqual(['mood.jpg']);
  });

  it('shows nothing instead of old results after an error', async () => {
    vi.spyOn(console, 'error').mockImplementation(() => {});
    const files = new FileSearch();
    files.hits = [hit('alt.pdf')];
    call.mockRejectedValue(new Error('broken'));
    files.find('mood', 'all');
    await vi.runAllTimersAsync();
    expect(files.hits).toEqual([]);
  });
});

describe('act', () => {
  it('removes a file that is gone and does not bring it back', async () => {
    const [stale, other] = [hit('weg.pdf'), hit('da.pdf')];
    call.mockResolvedValue([stale, other]);
    const files = new FileSearch();
    files.find('pdf', 'all');
    await vi.runAllTimersAsync();
    expect(await files.act(stale, () => Promise.reject(new Error('C:\\weg.pdf does not exist')))).toBe(false);
    expect(files.hits).toEqual([other]);
    expect(toast.mock.calls[0]![0]).toContain('weg.pdf');
    expect(call).toHaveBeenCalledWith('files_rescan');
    files.find('pdf', 'document');
    await vi.runAllTimersAsync();
    expect(files.hits).toEqual([other]);
  });

  it('keeps the file after any other error and reports it', async () => {
    const files = new FileSearch();
    files.hits = [hit('a.pdf')];
    expect(await files.act(files.hits[0]!, () => Promise.reject(new Error('access denied')))).toBe(false);
    expect(files.hits).toHaveLength(1);
    expect(attempt).toHaveBeenCalledOnce();
    expect(await files.act(files.hits[0]!, async () => {})).toBe(true);
  });
});

describe('the shelf', () => {
  const entry = (exists = true) => ({ id: 's1', path: 'C:\\a.pdf', exists }) as ShelfItem;

  it('takes the file only for the time of the drag', async () => {
    shelf.list.mockResolvedValueOnce([]).mockResolvedValue([entry()]);
    await new FileSearch().drag(hit('a.pdf'));
    expect(call).toHaveBeenCalledWith('shelf_drag', { ids: ['s1'] });
    expect(shelf.remove).toHaveBeenCalledWith('s1');
  });
  it('keeps a file that was there before', async () => {
    shelf.list.mockResolvedValue([entry()]);
    await new FileSearch().drag(hit('a.pdf'));
    expect(shelf.remove).not.toHaveBeenCalled();
  });
  it('is tidied up when the drag fails', async () => {
    shelf.list.mockResolvedValueOnce([]).mockResolvedValue([entry()]);
    call.mockImplementation(async (name: string) => {
      if (name === 'shelf_drag') throw new Error('failed');
    });
    await expect(new FileSearch().drag(hit('a.pdf'))).rejects.toThrow('failed');
    expect(shelf.remove).toHaveBeenCalledWith('s1');
  });
  it('reports a missing file, which the backend skips silently', async () => {
    shelf.list.mockResolvedValue([]);
    await expect(new FileSearch().shelve(hit('a.pdf'))).rejects.toThrow('no longer exists');
  });
});
