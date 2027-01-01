import type { Settings } from '$lib/types';

/** What maximized windows do at the edge of the dock: pass below it, end there, or push it away. */
export type Maximized = 'below' | 'end' | 'hide';

type Dock = Settings['dock'];

export const maximizedOf = ({ autohide, reserve }: Pick<Dock, 'autohide' | 'reserve'>): Maximized => (autohide ? 'hide' : reserve ? 'end' : 'below');

/** Hiding leaves `reserve` alone, so switching it off in the menu of the dock brings the old choice back. */
export const maximizedPatch = (choice: Maximized): Partial<Dock> => (choice === 'hide' ? { autohide: true } : { autohide: false, reserve: choice === 'end' });
