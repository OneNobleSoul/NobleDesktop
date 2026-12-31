/** Short type label for a file tile: `PDF`, `JPG`, empty for unknown or long endings. */
export function fileType(name: string): string {
  const m = /\.([a-z0-9]{1,4})$/i.exec(name);
  return m && m.index > 0 ? m[1]!.toUpperCase() : '';
}

export const baseName = (path: string): string => path.split(/[\\/]/).filter(Boolean).pop() ?? path;

/** `Entwurf.pdf` or `Entwurf.pdf und 2 weitere` for a copied list of files. */
export const fileList = (text: string): string[] => text.split('\n').map((l) => l.trim()).filter(Boolean).map(baseName);
