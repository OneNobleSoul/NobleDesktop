import { flushSync, mount, unmount } from 'svelte';
import { expect, it } from 'vitest';
import { World } from '$lib/companion/brain/world';
import { Ball } from '$lib/companion/toys/ball';
import { Treat } from '$lib/companion/toys/treat';
import Toys from './Toys.svelte';

it('draws once per call, also when an effect asks for it', () => {
  const world = new World(96);
  const treats = [new Treat(world, 'fish', 100, 100)];
  const toys = mount(Toys, { target: document.body, props: { size: 96, laser: false } });
  let runs = 0;
  const stop = $effect.root(() => {
    $effect(() => {
      runs++;
      toys.show(new Ball(world, 50, 50), treats);
    });
  });
  flushSync();
  expect(document.querySelectorAll('.treat')).toHaveLength(1);
  for (let i = 0; i < 5; i++) {
    toys.show(null, treats);
    flushSync();
  }
  expect(runs).toBe(1);
  toys.show(null, []);
  flushSync();
  expect(document.querySelectorAll('.treat')).toHaveLength(0);
  stop();
  void unmount(toys);
});
