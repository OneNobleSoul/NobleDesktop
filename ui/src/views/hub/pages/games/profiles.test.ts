import { beforeEach, expect, it } from 'vitest';
import { defaultSettings } from '$lib/defaults';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { AudioSession, GameProfile, Look, Settings } from '$lib/types';
import { addable, ANY, blank, gameName, isCounted, isWaiting, summary, volumeChoices, volumeName } from './profiles';

const known = [{ id: 'valorant', name: 'VALORANT' }, { id: 'cs2', name: 'Counter-Strike 2' }];
const looks = [{ id: 'nord', name: { de: 'Nordlicht', en: 'Northern lights' } }] as Look[];
const games = (change: Partial<Settings['games']> = {}): Settings['games'] => ({ ...defaultSettings().games, ...change });
const profile = (change: Partial<GameProfile> = {}): GameProfile => ({ ...blank('valorant', false), ...change });
const sound = (process: string, name: string) => ({ process, name }) as AudioSession;

beforeEach(() => setLanguage('de'));

it('offers every game without a profile, and first the one for all others', () => {
  const ids = (change: Partial<Settings['games']>) => addable(known, games(change)).map(({ id }) => id);
  expect(addable(known, games({ extra: ['kart.exe'] }))).toEqual([{ id: ANY, name: 'Jedes Spiel ohne eigenes Profil' }, ...known, { id: 'kart.exe', name: 'kart' }]);
  expect(ids({ skip: ['cs2'] })).toEqual([ANY, 'valorant']);
  expect(ids({ profiles: [blank('valorant', false), blank(ANY, false)] })).toEqual(['cs2']);
});

it('keeps the name of a game that is no longer in the list, and says that it does not count', () => {
  expect(gameName('kart.exe', known)).toBe('kart');
  expect(isCounted('kart.exe', known, games())).toBe(false);
  expect(isCounted('kart.exe', known, games({ extra: ['kart.exe'] }))).toBe(true);
  expect(isCounted('cs2', known, games({ skip: ['cs2'] }))).toBe(false);
  expect(isCounted(ANY, [], games())).toBe(true);
});

it('knows which profile waits for the next start', () => {
  const running = { id: 'valorant', name: 'VALORANT', since: 1 };
  const own = games({ profiles: [blank('valorant', false)] });
  expect(isWaiting('valorant', { running: null, profile: null }, own)).toBe(false);
  expect(isWaiting('valorant', { running, profile: 'valorant' }, own)).toBe(true);
  // Added while the game runs: the one for any game still counts.
  expect(isWaiting('valorant', { running, profile: ANY }, own)).toBe(true);
  expect(isWaiting(ANY, { running, profile: ANY }, own)).toBe(true);
  expect(isWaiting(ANY, { running, profile: null }, own)).toBe(false);
  expect(isWaiting(ANY, { running, profile: null }, games())).toBe(true);
  expect(isWaiting('cs2', { running, profile: 'valorant' }, own)).toBe(false);
});

it('says in a few words what a profile does', () => {
  const volumes = [{ program: 'discord.exe', volume: 30 }, { program: 'system', volume: 0 }];
  expect(summary(profile(), looks)).toBe('Ändert noch nichts');
  expect(summary(profile({ lookId: 'nord', turbo: true, volumes }), looks)).toBe('Look Nordlicht, Turbo, 2 Lautstärken');
  expect(summary(profile({ discreet: true, trueColors: true }), looks)).toBe('Ohne Nachtlicht, diskret');
  expect(summary(profile({ lookId: 'weg' }), looks)).toBe('Look weg (gibt es nicht mehr)');
  // Until the looks are loaded nothing is missing.
  expect(summary(profile({ lookId: 'nord' }), null)).toBe('Look nord');
  setLanguage('en');
  expect(summary(profile({ turbo: true, volumes: volumes.slice(1) }), looks)).toBe('Turbo, 1 volume');
});

it('offers programs to turn down, but no game and nothing twice', () => {
  const sessions = [sound('Spotify.exe', 'Spotify Music'), sound('chrome.exe', 'Google Chrome'), sound('kart.exe', 'Kart'), sound('msedgewebview2.exe', 'WebView'), sound('', 'System')];
  const chosen = profile({ volumes: [{ program: 'discord.exe', volume: 30 }] });
  expect(volumeChoices(sessions, chosen, games({ extra: ['kart.exe'] }))).toEqual([
    { program: 'spotify.exe', name: 'Spotify' }, { program: 'system', name: 'Systemsounds' }, { program: 'chrome.exe', name: 'Google Chrome' },
  ]);
  expect(volumeName('chrome.exe', sessions)).toBe('Google Chrome');
  expect(volumeName('vlc.exe', sessions)).toBe('vlc');
});
