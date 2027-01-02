import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { toasts } from '$lib/components/toast.svelte';
import { defaultSettings } from '$lib/defaults';
import { mergePatch } from '$lib/util/merge';
import { app, flushSettings } from '$lib/state/app.svelte';
import { setLanguage } from '$lib/state/i18n.svelte';
import type { DiscreetState, Env, GameProfile, GamesState, Look, Settings } from '$lib/types';
import Profiles from './Profiles.svelte';
import { blank } from './profiles';

const KNOWN_FILE = 'cs2.exe';
const backend = vi.hoisted(() => ({ games: {} as unknown, discreet: 'off', stored: {} as Settings }));
vi.mock('$lib/ipc', () => ({
  isTauri: false,
  on: () => () => {},
  call: async (cmd: string, args?: { patch: Partial<Settings> }) => {
    if (cmd === 'games_state') return structuredClone(backend.games);
    if (cmd === 'list_looks') return [{ id: 'nord', name: { de: 'Nordlicht', en: 'Northern lights' } }] as Look[];
    if (cmd === 'audio_state') return { sessions: [{ id: 'a', process: 'chrome.exe', name: 'Google Chrome' }] };
    if (cmd === 'discreet_state') return { status: backend.discreet } as DiscreetState;
    if (cmd === 'patch_settings') backend.stored = mergePatch(backend.stored, args!.patch);
    // Like the real one, which never keeps the file of a game.
    for (const profile of backend.stored.games.profiles) profile.volumes = profile.volumes.filter(({ program }) => program !== KNOWN_FILE);
    return structuredClone(backend.stored);
  },
}));

let page: ReturnType<typeof mount> | undefined;
async function settle(): Promise<string> {
  flushSync();
  await new Promise((done) => setTimeout(done));
  flushSync();
  return document.body.textContent;
}
function open(profiles: GameProfile[], state: Partial<GamesState> = {}, change: (settings: Settings) => void = () => {}): Promise<string> {
  const settings = { ...defaultSettings(), language: 'de' as const };
  settings.modules.games = true;
  settings.games.profiles = profiles;
  change(settings);
  backend.stored = structuredClone(settings);
  backend.games = { running: null, profile: null, known: [{ id: 'valorant', name: 'VALORANT' }, { id: 'cs2', name: 'Counter-Strike 2' }], days: [], ...state };
  app.settings = settings;
  app.env = { osBuild: 22631 } as Env;
  page = mount(Profiles, { target: document.body });
  return settle();
}
const button = (name: string) => [...document.querySelectorAll('button')].find((b) => (b.ariaLabel ?? b.textContent).trim() === name);
const line = (name: string) => [...document.querySelectorAll<HTMLButtonElement>('.line')].find((b) => b.textContent.includes(name))!;
const select = (label: string) => document.querySelector<HTMLSelectElement>(`select[aria-label="${label}"]`)!;
const choose = (label: string, value: string) => {
  select(label).value = value;
  select(label).dispatchEvent(new Event('change', { bubbles: true }));
};
const profiles = () => app.settings.games.profiles;
const running = { id: 'valorant', name: 'VALORANT', since: 1 };

beforeEach(() => {
  setLanguage('de');
  backend.discreet = 'off';
  toasts.length = 0;
});
afterEach(async () => {
  await flushSettings();
  if (page) await unmount(page);
  page = undefined;
  document.body.innerHTML = '';
});

it('adds a profile that changes nothing by itself, and opens it', async () => {
  expect(await open([], {}, (s) => (s.games.turbo = true))).toContain('Noch kein Profil');
  choose('Spiel für das neue Profil', 'valorant');
  await settle();
  button('Profil anlegen')!.click();
  await settle();
  expect(profiles()).toEqual([blank('valorant', true)]);
  expect(line('VALORANT').ariaExpanded).toBe('true');
  expect(document.activeElement).toBe(line('VALORANT'));
  expect([...select('Spiel für das neue Profil').options].map((o) => o.value)).toEqual(['any', 'cs2']);
});

it('changes one profile and leaves the others alone', async () => {
  await open([blank('cs2', false), blank('valorant', false)]);
  line('VALORANT').click();
  await settle();
  choose('Look', 'nord');
  button('Nachtlicht aussetzen')!.click();
  button('Discord hinzufügen')!.click();
  const text = await settle();
  expect(text).toContain('Look Nordlicht, ohne Nachtlicht, 1 Lautstärke');
  expect(profiles()).toEqual([blank('cs2', false), { ...blank('valorant', false), lookId: 'nord', trueColors: true, volumes: [{ program: 'discord.exe', volume: 30 }] }]);
  const slider = document.querySelector<HTMLInputElement>('input[type="range"]')!;
  slider.value = '45';
  slider.dispatchEvent(new Event('input', { bubbles: true }));
  expect(await settle()).toContain('45 %');
  expect(profiles()[1]!.volumes[0]!.volume).toBe(30);
  slider.dispatchEvent(new Event('change', { bubbles: true }));
  expect(profiles()[1]!.volumes[0]!.volume).toBe(45);
  button('Discord entfernen')!.click();
  expect(profiles()[1]!.volumes).toEqual([]);
});

it('has one switch for turbo in any game', async () => {
  const text = await open([blank('any', false)], {}, (s) => (s.games.turbo = true));
  expect(text).toContain('Turbo');
  line('Jedes Spiel').click();
  expect(await settle()).toContain('auch auf dem Tab Spielen');
  button('Turbo einschalten')!.click();
  expect(app.settings.games.turbo).toBe(false);
  expect(await settle()).toContain('Ändert noch nichts');
});

it('deletes a profile and brings it back', async () => {
  const kept = { ...blank('valorant', true), lookId: 'nord' };
  await open([kept, blank('cs2', false)]);
  line('VALORANT').click();
  await settle();
  button('Profil löschen')!.click();
  await settle();
  expect(profiles()).toEqual([blank('cs2', false)]);
  expect(document.activeElement).toBe(line('Counter-Strike'));
  toasts[0]!.action!.run();
  expect(profiles()).toEqual([kept, blank('cs2', false)]);
});

it('says what is in force and that changes wait', async () => {
  const text = await open([blank('valorant', false), blank('cs2', false)], { running, profile: 'valorant' });
  expect(text.match(/Gerade aktiv/g)).toHaveLength(1);
  line('VALORANT').click();
  expect(await settle()).toContain('Änderungen gelten ab dem nächsten Start.');
  line('Counter-Strike').click();
  expect(await settle()).not.toContain('Änderungen gelten');
  app.settings.modules.games = false;
  const off = await settle();
  expect(off).toContain('Das gilt erst, wenn Spiele erkannt werden.');
  expect(off).not.toContain('Gerade aktiv');
});

it('names a look and a game that are gone', async () => {
  const text = await open([{ ...blank('kart.exe', false), lookId: 'herbst' }]);
  expect(text).toContain('Look herbst (gibt es nicht mehr)');
  line('kart').click();
  expect(await settle()).toContain('Dieses Spiel zählt gerade nicht als Spiel.');
  expect(select('Look').selectedOptions[0]!.textContent).toBe('herbst (gibt es nicht mehr)');
});

it('takes a closed program by its file, but no game', async () => {
  await open([blank('valorant', false)]);
  line('VALORANT').click();
  await settle();
  const enter = async (value: string) => {
    const input = document.querySelector<HTMLInputElement>('input[aria-label="Name der Datei"]')!;
    input.value = value;
    input.dispatchEvent(new Event('input', { bubbles: true }));
    flushSync();
    button('Hinzufügen')!.click();
    await settle();
    await flushSettings();
    return settle();
  };
  expect(await enter('C:\\vlc.exe')).toContain('ohne Ordner');
  await enter('VLC');
  expect(profiles()[0]!.volumes).toEqual([{ program: 'vlc.exe', volume: 30 }]);
  expect(await enter('vlc.exe')).toContain('Steht schon in der Liste.');
  expect(await enter(KNOWN_FILE)).toContain('cs2.exe lässt sich hier nicht einstellen.');
  expect(profiles()[0]!.volumes).toHaveLength(1);
});

it('does not offer discreet mode where Windows has none', async () => {
  backend.discreet = 'unsupported';
  await open([blank('valorant', false)]);
  line('VALORANT').click();
  expect(await settle()).toContain('Über Remotedesktop geht es nicht.');
  expect(button('Diskret einschalten')!.disabled).toBe(true);
});
