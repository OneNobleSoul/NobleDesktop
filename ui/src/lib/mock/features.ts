// Simulated backend of island, quick settings, file search, desktop icons, boards and downloads.
// Every feature has its own file, `mock.ts` joins them.

import type { Args, Commands, Events, Result } from '../ipc';
import { boardMock } from './board';
import { desktopMock } from './desktop';
import { downloadsMock } from './downloads';
import { filesMock } from './files';
import { islandMock } from './island';
import { quickMock } from './quick';

export type Handlers<C extends keyof Commands> = { [K in C]: (args: Args<K>) => Result<K> | Promise<Result<K>> };
export type Emit = <E extends keyof Events>(event: E, payload: Events[E]) => void;

/** `empty` is the state after the installation. */
export const featureMocks = (emit: Emit, empty: boolean) => ({
  ...islandMock(emit, empty),
  ...quickMock(emit, empty),
  ...filesMock(emit, empty),
  ...desktopMock(emit, empty),
  ...boardMock(emit, empty),
  ...downloadsMock(emit, empty),
});
