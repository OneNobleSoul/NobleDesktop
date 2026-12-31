import { expect, test } from 'vitest';

// Windows ignores case: there `./disk.svelte` finds Disk.svelte instead of disk.svelte.ts.
test('no import can hit two files on Windows', () => {
  const files = Object.keys(import.meta.glob('./**/*.{ts,svelte}'));
  const seen = new Map<string, string>();
  const clashes: string[][] = [];
  for (const file of files) {
    for (const name of new Set([file, file.replace(/\.ts$/, '')])) {
      const other = seen.get(name.toLowerCase());
      if (other && other !== file) clashes.push([other, file]);
      seen.set(name.toLowerCase(), file);
    }
  }
  expect(files.length).toBeGreaterThan(100);
  expect(clashes).toEqual([]);
});
