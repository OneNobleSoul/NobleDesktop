// The fonts of our looks for widgets from files. Such a page cannot load them by itself.
import bricolage from '@fontsource-variable/bricolage-grotesque/files/bricolage-grotesque-latin-wght-normal.woff2?url';
import fraunces from '@fontsource-variable/fraunces/files/fraunces-latin-wght-normal.woff2?url';
import hanken from '@fontsource-variable/hanken-grotesk/files/hanken-grotesk-latin-wght-normal.woff2?url';
import jetbrains from '@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2?url';
import nunito from '@fontsource-variable/nunito/files/nunito-latin-wght-normal.woff2?url';
import pixelify from '@fontsource-variable/pixelify-sans/files/pixelify-sans-latin-wght-normal.woff2?url';

const FILES: Record<string, string> = {
  'Bricolage Grotesque Variable': bricolage, 'Fraunces Variable': fraunces, 'Hanken Grotesk Variable': hanken,
  'JetBrains Mono Variable': jetbrains, 'Nunito Variable': nunito, 'Pixelify Sans Variable': pixelify,
};
const loaded = new Map<string, Promise<ArrayBuffer>>();

async function load(url: string): Promise<ArrayBuffer> {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`font: ${answer.status}`);
  return answer.arrayBuffer();
}

/** Font file for a family of `theme.ts`, loaded once per window. Null for families that Windows brings. */
export async function guestFont(family: string): Promise<ArrayBuffer | null> {
  const url = FILES[family];
  if (!url) return null;
  const file = loaded.get(family) ?? load(url);
  loaded.set(family, file);
  try {
    return await file;
  } catch (e) {
    // The widget takes the next family in the list. Another one may have more luck.
    loaded.delete(family);
    console.info(family, e);
    return null;
  }
}

/** The families a theme names first, which are the ones it is made for. */
export const familiesOf = (theme: Record<string, string>): string[] =>
  [...new Set([theme['--font'], theme['--font-display']].flatMap((list) => /^'(.+?)'/.exec(list ?? '')?.[1] ?? []))];

export async function guestFonts(families: string[]): Promise<{ family: string; data: ArrayBuffer }[]> {
  const files = await Promise.all(families.map(async (family) => ({ family, data: await guestFont(family) })));
  return files.flatMap(({ family, data }) => (data ? [{ family, data }] : []));
}
