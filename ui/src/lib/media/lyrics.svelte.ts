// Song texts from lrclib.net, only when the module `lyrics` is switched on.

import type { MediaState } from '$lib/types';

export interface LyricLine { at: number; text: string }
export interface Lyrics {
  /** `off` means the module is switched off, `none` that the service does not know the song. */
  status: 'off' | 'idle' | 'loading' | 'none' | 'ready' | 'error';
  /** With times in milliseconds, sorted. Empty when only the plain text is known. */
  lines: LyricLine[];
  plain: string;
}

/** Index of the line sung at this moment, -1 before the first one. */
export function lineAt(lines: LyricLine[], positionMs: number): number {
  let at = -1;
  while (at + 1 < lines.length && lines[at + 1]!.at <= positionMs) at++;
  return at;
}

/** Follows the player. Call it while a component starts. */
export function useLyrics(_media: () => MediaState): { readonly value: Lyrics } {
  return { value: { status: 'off', lines: [], plain: '' } };
}
