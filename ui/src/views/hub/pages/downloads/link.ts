const BRACKETS: Record<string, string> = { ')': '(', ']': '[', '}': '{' };

/** Full stops, quotes and brackets around a link in a text do not belong to it. */
function trimmed(link: string): string {
  for (;;) {
    const last = link.at(-1)!;
    const isLoose = BRACKETS[last] ? !link.includes(BRACKETS[last]) : /[.,;:!?'"»«“”>]/.test(last);
    if (!isLoose) return link;
    link = link.slice(0, -1);
  }
}

const FULL = /https?:\/\/[^\s<>"]+/i;

/** True for a whole link and not only a part of one. */
export const hasLink = (text: string): boolean => FULL.test(text);

/** The first web address in a text, for example in a shared message. Null when there is none. */
export function findLink(text: string): string | null {
  const full = FULL.exec(text)?.[0];
  const bare = /^\s*((?:[\p{L}\p{N}-]+\.)+\p{L}{2,}(?:[/?#]\S*)?)\s*$/u.exec(text)?.[1];
  const link = full ?? (bare && `https://${bare}`);
  if (!link) return null;
  const clean = trimmed(link);
  return URL.canParse(clean) ? clean : null;
}
