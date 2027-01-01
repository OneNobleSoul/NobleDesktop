import type { DiscreetState, DiscreetStatus } from '../types';
import type { Emit, Handlers } from './features';
import { later, param } from './tools';

/** A desktop without any window of NobleDesktop. */
const screen = `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720">
<defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="#27335c"/><stop offset="1" stop-color="#b9707f"/></linearGradient></defs>
<rect width="1280" height="720" fill="url(#g)"/><path d="M0 520 260 380 470 500 760 330 1280 560V720H0z" fill="#1c2340"/>
<rect x="240" y="110" width="720" height="430" rx="10" fill="#f4f5f8"/><rect x="240" y="110" width="720" height="34" rx="10" fill="#dfe2ea"/>
<path d="M280 190h420M280 230h560M280 270h500M280 310h540M280 350h300" stroke="#a7adbd" stroke-width="12" stroke-linecap="round"/>
<rect y="676" width="1280" height="44" fill="#101426"/></svg>`)}`;

/**
 * `?discreet=on`, `partly`, `unsupported` and `remote` choose the status. With `call` an automatic call has
 * switched it on, `unproven` is an older version of Windows, `loading` never answers and `error` fails.
 */
export function discreetMock(emit: Emit, _empty: boolean): Handlers<'discreet_state' | 'discreet_set' | 'discreet_preview'> {
  const mode = param('discreet');
  const isRemote = mode === 'remote';
  const status = ({ on: 'on', call: 'on', partly: 'partly', unsupported: 'unsupported', remote: 'unsupported' } as Record<string, DiscreetStatus>)[mode] ?? 'off';
  const isOn = status === 'on' || status === 'partly';
  let state: DiscreetState = {
    status, reason: mode === 'call' ? 'call' : isOn ? 'manual' : null, app: mode === 'call' ? 'Discord' : '', hidden: status === 'partly' ? ['island', 'desk-1', 'desk-2'] : [],
    proven: mode !== 'unproven' && mode !== 'unsupported',
  };
  return {
    discreet_state: () => {
      if (mode === 'loading') return new Promise<DiscreetState>(() => {});
      if (mode === 'error') throw new Error('access denied');
      return structuredClone(state);
    },
    discreet_set: ({ on }) => {
      if (on && state.status === 'unsupported') throw new Error(isRemote ? 'discreet mode does not work over Remote Desktop' : 'discreet mode needs Windows 10 version 2004');
      state = { ...state, status: on ? 'on' : 'off', reason: on ? 'manual' : null, app: '', hidden: [] };
      emit('discreet', state);
      return structuredClone(state);
    },
    discreet_preview: () => later({ image: screen, width: 1280, height: 720 }, 400),
  };
}
