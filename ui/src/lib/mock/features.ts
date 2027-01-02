// Simulated backend of the features. Every one has its own file, `mock.ts` joins them.

import type { Args, Commands, Events, Result } from '../ipc';
import { backupMock } from './backup';
import { besideMock } from './beside';
import { boardMock } from './board';
import { calendarMock } from './calendar';
import { desktopMock } from './desktop';
import { companionMock } from './companion';
import { discreetMock } from './discreet';
import { downloadsMock } from './downloads';
import { filesMock } from './files';
import { gamesMock } from './games';
import { guestsMock } from './guests';
import { islandMock } from './island';
import { quickMock } from './quick';
import { reportMock } from './report';
import { rewardsMock } from './rewards';
import { screenshotMock } from './screenshot';
import { screenTextMock } from './screentext';
import { snippetsMock } from './snippets';
import { updatesMock } from './updates';
import { workspacesMock } from './workspaces';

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
  ...workspacesMock(emit, empty),
  ...calendarMock(emit, empty),
  ...companionMock(emit, empty),
  ...rewardsMock(emit, empty),
  ...gamesMock(emit, empty),
  ...besideMock(emit, empty),
  ...guestsMock(emit, empty),
  ...discreetMock(emit, empty),
  ...screenTextMock(emit, empty),
  ...screenshotMock(emit, empty),
  ...snippetsMock(emit, empty),
  ...backupMock(emit, empty),
  ...updatesMock(emit, empty),
  ...reportMock(emit, empty),
});
