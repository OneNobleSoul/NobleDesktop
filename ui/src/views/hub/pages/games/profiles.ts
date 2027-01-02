import { local, translator } from '$lib/state/i18n.svelte';
import type { AudioSession, Game, GameProfile, GamesState, Look, Settings } from '$lib/types';

/** Key of the profile for every game without one of its own. */
export const ANY = 'any';
/** Key of the sounds of Windows in a list of volumes. */
export const SYSTEM = 'system';
/** The app keeps no more than this. */
export const MAX_PROFILES = 50;
export const MAX_VOLUMES = 12;
/** What is new starts quieter, without being gone. */
export const NEW_VOLUME = 30;

const t = translator({
  any: ['Jedes Spiel ohne eigenes Profil', 'Any game without its own profile'],
  nothing: ['Ändert noch nichts', 'Changes nothing yet'],
  lost: ['{id} (gibt es nicht mehr)', '{id} (no longer there)'],
  look: ['Look {name}', 'look {name}'], turbo: ['Turbo', 'turbo'], trueColors: ['ohne Nachtlicht', 'no night light'], discreet: ['diskret', 'discreet'],
  volume: ['1 Lautstärke', '1 volume'], volumes: ['{n} Lautstärken', '{n} volumes'],
  system: ['Systemsounds', 'System sounds'],
});

type Games = Settings['games'];

/** Takes over the turbo that counted until now, so that adding a profile changes nothing. */
export const blank = (game: string, turbo: boolean): GameProfile => ({ game, lookId: '', turbo, trueColors: false, discreet: false, volumes: [] });

const withoutExe = (file: string): string => file.replace(/\.exe$/, '');

/** Also names a game that is no longer in the list. */
export const gameName = (id: string, known: readonly Game[]): string => (id === ANY ? t('any') : (known.find((game) => game.id === id)?.name ?? withoutExe(id)));

const counted = (known: readonly Game[], { skip, extra }: Games): string[] => [...known.map(({ id }) => id).filter((id) => !skip.includes(id)), ...extra];

/** What can still get a profile. */
export function addable(known: readonly Game[], games: Games): Game[] {
  const used = new Set(games.profiles.map(({ game }) => game));
  return [ANY, ...counted(known, games)].filter((id) => !used.has(id)).map((id) => ({ id, name: gameName(id, known) }));
}

/** False for a profile nothing can start, because its game has been taken off the list. */
export const isCounted = (id: string, known: readonly Game[], games: Games): boolean => id === ANY || counted(known, games).includes(id);

/** True while changes to this profile have to wait for the next start of a game. */
export function isWaiting(id: string, { running, profile }: Pick<GamesState, 'running' | 'profile'>, { profiles }: Games): boolean {
  if (!running) return false;
  return id === profile || id === (profiles.some(({ game }) => game === running.id) ? running.id : ANY);
}

/** `looks` is null as long as they are not known. */
export function lookName(id: string, looks: readonly Look[] | null): string {
  const look = looks?.find((look) => look.id === id);
  return look ? local(look.name) : looks ? t('lost', { id }) : id;
}

/** What a profile does, in a few words. */
export function summary({ lookId, turbo, trueColors, discreet, volumes }: GameProfile, looks: readonly Look[] | null): string {
  const parts: string[] = [];
  if (lookId) parts.push(t('look', { name: lookName(lookId, looks) }));
  if (turbo) parts.push(t('turbo'));
  if (trueColors) parts.push(t('trueColors'));
  if (discreet) parts.push(t('discreet'));
  if (volumes.length) parts.push(volumes.length === 1 ? t('volume') : t('volumes', { n: volumes.length }));
  const text = parts.join(', ') || t('nothing');
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export interface Program { program: string; name: string }
/** Offered also while they are closed. */
const COMMON: readonly Program[] = [{ program: 'discord.exe', name: 'Discord' }, { program: 'spotify.exe', name: 'Spotify' }];
/** Many programs show web pages with it. The app knows their own names, so this one alone says nothing. */
const WEB_VIEW = 'msedgewebview2.exe';

const withSound = (sessions: readonly AudioSession[]): Program[] =>
  sessions.filter(({ process }) => process).map(({ process, name }) => ({ program: process.toLowerCase(), name }));

export function volumeName(program: string, sessions: readonly AudioSession[]): string {
  if (program === SYSTEM) return t('system');
  return [...COMMON, ...withSound(sessions)].find((other) => other.program === program)?.name || withoutExe(program);
}

/** Programs to choose from. The sessions come without the games the app knows itself. */
export function volumeChoices(sessions: readonly AudioSession[], { volumes }: GameProfile, { extra }: Games): Program[] {
  const taken = new Set([...volumes.map(({ program }) => program), ...extra, WEB_VIEW]);
  const all = [...COMMON.map(({ program }) => program), SYSTEM, ...withSound(sessions).map(({ program }) => program)];
  return [...new Set(all)].filter((program) => !taken.has(program)).map((program) => ({ program, name: volumeName(program, sessions) }));
}
