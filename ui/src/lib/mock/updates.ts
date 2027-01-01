import type { UpdateState, UpdateStep } from '../types';
import type { Emit, Handlers } from './features';
import { later, param } from './tools';

const NEW = '0.2.0';
const problems: Record<string, string> = {
  offline: 'GitHub cannot be reached',
  none: 'no release has been published yet',
  busy: 'GitHub asks to try again later',
};

/**
 * `?update=new` has a version that can be installed, `?update=page` one that can only be downloaded.
 * With `offline`, `none` and `busy` the check fails, with `signature` the installation.
 */
export function updatesMock(emit: Emit, empty: boolean): Handlers<'update_state' | 'update_check' | 'update_install'> {
  const mode = param('update');
  const found = { version: NEW, canInstall: mode !== 'page', page: `https://github.com/OneNobleSoul/NobleDesktop/releases/tag/v${NEW}` };
  const hasNew = ['new', 'page', 'signature'].includes(mode);
  const state: UpdateState = {
    version: '', canInstall: false, page: '', checkedAt: empty ? 0 : Date.now() - 3 * 36e5, step: 'idle', ...(hasNew ? found : {}),
  };
  const go = (step: UpdateStep) => {
    state.step = step;
    emit('update:state', state);
  };
  return {
    update_state: () => ({ ...state }),
    update_check: async () => {
      if (state.step !== 'idle') return { ...state };
      go('checking');
      await later(null, 900);
      const problem = problems[mode];
      if (!problem) Object.assign(state, { checkedAt: Date.now() }, hasNew ? found : {});
      go('idle');
      if (problem) throw new Error(problem);
      return { ...state };
    },
    update_install: async () => {
      if (!state.canInstall) throw new Error('there is no update to install');
      go('downloading');
      await later(null, 2500);
      if (mode === 'signature') {
        go('idle');
        throw new Error('the update has no valid signature');
      }
      go('starting');
      await later(null, 1500);
      // The real app is closed by now.
      go('idle');
    },
  };
}
