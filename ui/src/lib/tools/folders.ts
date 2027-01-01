// Names of folders the way Explorer shows them.
import type { LocalText } from '../types';

/** On the disk these folders have English names, in Explorer those of the Windows language. */
const PERSONAL: Record<string, LocalText> = {
  desktop: 'Desktop',
  documents: { de: 'Dokumente', en: 'Documents' },
  downloads: 'Downloads',
  pictures: { de: 'Bilder', en: 'Pictures' },
  music: { de: 'Musik', en: 'Music' },
  videos: 'Videos',
};

const parts = (path: string): string[] => path.split(/[\\/]/).filter(Boolean);

/** Name of a searched folder. A drive keeps its letter. */
export function folderName(path: string): LocalText {
  const name = parts(path).at(-1) ?? path;
  return PERSONAL[name.toLowerCase()] ?? name;
}

/** The folders that lead to a file, starting with the searched folder it lies in. */
export function trail(path: string, searched: string[]): LocalText[] {
  const steps = parts(path).slice(0, -1);
  const inside = (root: string[]) => root.length <= steps.length && root.every((step, i) => step.toLowerCase() === steps[i]!.toLowerCase());
  const root = searched.map(parts).filter(inside).sort((a, b) => b.length - a.length)[0];
  return root ? [folderName(root.at(-1)!), ...steps.slice(root.length)] : steps;
}

/** Leaves out steps in the middle until the text fits. Start and end say the most. */
export function shorten(steps: string[], limit: number): string {
  for (let left = steps.length - 1; left > 0; left--) {
    const text = (left === steps.length - 1 ? steps : [steps[0]!, '…', ...steps.slice(-left)]).join(' › ');
    if (text.length <= limit || left === 1) return text;
  }
  return steps.join(' › ');
}
