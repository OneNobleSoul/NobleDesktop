import { attempt } from '../../components/toast.svelte';
import { call } from '../../ipc';

const AGAIN_MS = 3000;
let last = { id: '', at: -Infinity };

/** Opens the meeting of an appointment in the browser. A double click opens it once. */
export async function join(id: string): Promise<void> {
  const now = performance.now();
  if (last.id === id && now - last.at < AGAIN_MS) return;
  last = { id, at: now };
  await attempt(() => call('appointment_join', { id }));
}
