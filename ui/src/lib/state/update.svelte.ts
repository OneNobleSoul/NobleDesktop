import { call } from '../ipc';
import { live } from '../tools/live';
import type { UpdateState } from '../types';

/** What is known about a newer version. Read it anywhere, `watchUpdate` keeps it fresh. */
export const update = $state<UpdateState>({ version: '', canInstall: false, page: '', checkedAt: 0, step: 'idle' });

/** Loads the state once and follows its event. Never asks the network. Returns a function that stops it. */
export const watchUpdate = (): (() => void) => live('update:state', () => call('update_state'), (next) => Object.assign(update, next));
