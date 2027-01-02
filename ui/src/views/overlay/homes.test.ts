import { expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import type { Arrival, CompanionPlace } from '$lib/types';
import { animalsOn, secondAt, secondHome } from './homes';

function settings(enabled: boolean, apart = false, monitor = 1) {
  const all = defaultSettings();
  Object.assign(all.companion.second, { enabled, apart, monitor });
  return all;
}

it('knows where the second one is', () => {
  // The same table as in src-tauri/src/companion.rs: settings, monitors, first at, guest, second at.
  const table: [[boolean, boolean, number], number, number, boolean, number | null][] = [
    [[false, false, 1], 2, 0, false, null],
    [[false, true, 1], 2, 0, false, null],
    [[true, false, 1], 2, 0, false, 0],
    [[true, false, 0], 3, 2, false, 2],
    [[true, true, 1], 2, 0, false, 1],
    [[true, true, 1], 2, 1, false, 1],
    [[true, true, 1], 1, 0, false, 0],
    [[true, true, 1], 2, 0, true, 0],
    [[true, true, 7], 3, 2, false, 2],
    [[true, false, 1], 2, 0, true, 0],
  ];
  for (const [[enabled, apart, home], monitors, monitor, guest, expected] of table) {
    expect(secondAt(settings(enabled, apart, home).companion, monitors, { monitor, guest }), `${enabled} ${apart} ${home}, ${monitors}, ${monitor}, ${guest}`).toBe(expected);
  }
  expect(secondHome(settings(true, false).companion, 2)).toBeNull();
});

const wear = { first: defaultSettings().appearance.companion.wear, second: defaultSettings().companion.second.look.wear };
const on = (monitor: number, place: CompanionPlace, all = settings(true), monitors = 2) =>
  animalsOn(monitor, place, all, monitors, wear, 1000).map(({ who, arrival, behind, follows }) => ({ who, from: arrival && arrival.side, behind, follows }));

it('walks in from the side when nobody has seen it come', () => {
  expect(on(0, { monitor: 0, arrival: null })).toEqual([{ who: 'first', from: null, behind: false, follows: true }, { who: 'second', from: 'right', behind: false, follows: true }]);
  expect(on(1, { monitor: 0, arrival: null })).toEqual([]);
});

it('comes one after the other', () => {
  const place: CompanionPlace = { monitor: 1, arrival: { side: 'left' } };
  expect(on(1, place).map((a) => [a.from, a.behind])).toEqual([['left', false], ['left', true]]);
});

it('only lets the one fall that was in the hand', () => {
  const hand = (x: number, who?: Arrival['who']): CompanionPlace => ({ monitor: 1, arrival: { side: 'hand', x, y: 5, who } });
  expect(on(1, hand(200)).map((a) => a.from)).toEqual(['hand', 'left']);
  expect(on(1, hand(900, 'first')).map((a) => a.from)).toEqual(['hand', 'right']);
  expect(on(1, hand(900, 'second')).map((a) => a.from)).toEqual(['right', 'hand']);
});

it('lives on its own screen', () => {
  const apart = settings(true, true, 1);
  const place: CompanionPlace = { monitor: 0, arrival: { side: 'left' }, second: null };
  expect(on(0, place, apart)).toEqual([{ who: 'first', from: 'left', behind: false, follows: true }]);
  expect(on(1, place, apart)).toEqual([{ who: 'second', from: 'right', behind: false, follows: false }]);
  expect(on(1, { ...place, second: { side: 'hand', x: 4, y: 5, who: 'second' } }, apart).map((a) => a.from)).toEqual(['hand']);
  // A visit of the first one does not take it along.
  expect(on(1, { monitor: 1, arrival: { side: 'left' } }, apart).map((a) => [a.who, a.follows])).toEqual([['first', true], ['second', false]]);
  // Its monitor is gone, or a game is there.
  expect(on(0, place, apart, 1).map((a) => [a.who, a.behind, a.follows])).toEqual([['first', false, true], ['second', true, true]]);
  expect(on(0, { ...place, guest: true }, apart).map((a) => a.who)).toEqual(['first', 'second']);
  expect(on(1, { ...place, guest: true }, apart)).toEqual([]);
});
