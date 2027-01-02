import { expect, it, vi } from 'vitest';
import { Deliveries } from './deliveries.svelte';
import type { Doc } from './marks';

const doc = (w: number): Doc => ({ crop: { x: 0, y: 0, w, h: 1 }, marks: [] });

/** Each delivery waits until the test ends it. */
function open() {
  const sent: string[] = [];
  const ends: ((worked: boolean) => void)[] = [];
  const deliveries = new Deliveries((way, { crop }) => {
    sent.push(`${way} ${crop.w}`);
    return new Promise((end) => ends.push(end));
  });
  const end = async (worked = true) => {
    await vi.waitFor(() => expect(ends).not.toHaveLength(0));
    ends.shift()!(worked);
  };
  return { deliveries, sent, end };
}

it('saves after a copy that is still under way', async () => {
  const { deliveries, sent, end } = open();
  const copied = deliveries.add('copy', doc(1));
  const saved = deliveries.add('save', doc(1));
  expect(deliveries.isBusy).toBe(true);
  await end();
  expect(await copied).toBe(true);
  expect(deliveries.isBusy).toBe(true);
  await end();
  expect(await saved).toBe(true);
  expect(sent).toEqual(['copy 1', 'save 1']);
  expect(deliveries.isBusy).toBe(false);
});

it('saves the newest picture once more, however often the key was pressed', async () => {
  const { deliveries, sent, end } = open();
  const first = deliveries.add('save', doc(1));
  await vi.waitFor(() => expect(sent).toHaveLength(1));
  const later = [2, 3].map((w) => deliveries.add('save', doc(w)));
  await end();
  await end();
  expect(await Promise.all([first, ...later])).toEqual([true, true, true]);
  expect(sent).toEqual(['save 1', 'save 3']);
});

it('does not send the same picture twice', async () => {
  const { deliveries, sent, end } = open();
  const same = doc(1);
  const first = deliveries.add('save', same);
  await vi.waitFor(() => expect(sent).toHaveLength(1));
  const second = deliveries.add('save', same);
  await end();
  await Promise.all([first, second]);
  expect(sent).toEqual(['save 1']);
});

it('goes on after one that did not work, and `done` waits for all', async () => {
  const { deliveries, end } = open();
  const copied = deliveries.add('copy', doc(1));
  const saved = deliveries.add('save', doc(1));
  const isDone = vi.fn();
  void deliveries.done.then(isDone);
  await end(false);
  expect(await copied).toBe(false);
  expect(isDone).not.toHaveBeenCalled();
  await end();
  expect(await saved).toBe(true);
  expect(isDone).toHaveBeenCalled();
  await deliveries.done;
});
