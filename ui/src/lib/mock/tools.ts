/** Resolves after a moment, like an answer of the real backend. */
export const later = <T>(value: T, ms: number) => new Promise<T>((done) => setTimeout(() => done(value), ms));

/** Value of `?<name>=`, or an empty text. Chooses a special state for screenshots and tests. */
export const param = (name: string): string => new URLSearchParams(typeof location === 'undefined' ? '' : location.search).get(name) ?? '';
