/** Font file for a family of `theme.ts`, loaded once per window. Null for families that Windows brings. */
export async function guestFont(_family: string): Promise<ArrayBuffer | null> {
  return null;
}
