// What was typed into the placeholders last. It lives as long as the page of the flyouts, which is until the app
// ends, and is never written anywhere.

const MAX = 50;
const values = new Map<string, string>();

export const remembered = (name: string): string => values.get(name) ?? '';
export const hasValues = (): boolean => values.size > 0;
export const forget = (): void => values.clear();

export function remember(name: string, value: string): void {
  values.delete(name);
  values.set(name, value);
  if (values.size > MAX) values.delete(values.keys().next().value!);
}
