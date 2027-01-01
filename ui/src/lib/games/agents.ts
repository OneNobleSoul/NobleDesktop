// The agents of VALORANT by role, and the dice that choose between them.
import { randomBelow } from '../tools/random';

export const ROLES = ['duelist', 'initiator', 'controller', 'sentinel'] as const;
export type Role = (typeof ROLES)[number];
/** An agent the user has added may come without a role. */
export interface Agent { name: string; role: Role | null }
/** Whole number in 0..max-1. */
export type Random = (max: number) => number;

const KNOWN: Record<Role, string[]> = {
  duelist: ['Jett', 'Phoenix', 'Raze', 'Reyna', 'Yoru', 'Neon', 'Iso', 'Waylay', 'Hush'],
  initiator: ['Sova', 'Breach', 'Skye', 'KAY/O', 'Fade', 'Gekko', 'Tejo'],
  controller: ['Brimstone', 'Viper', 'Omen', 'Astra', 'Harbor', 'Clove', 'Miks'],
  sentinel: ['Sage', 'Cypher', 'Killjoy', 'Chamber', 'Deadlock', 'Vyse', 'Veto'],
};
const known: Agent[] = ROLES.flatMap((role) => KNOWN[role].map((name) => ({ name, role })));

const same = (a: string, b: string): boolean => a.toLowerCase() === b.toLowerCase();
const isRole = (text: string): text is Role => ROLES.some((role) => role === text);

/** Added agents are stored as `Name` or `Name/role`. */
export const writeAgent = ({ name, role }: Agent): string => (role ? `${name}/${role}` : name);
export function readAgent(entry: string): Agent {
  const at = entry.lastIndexOf('/');
  const role = entry.slice(at + 1);
  // A name can have a slash as well, such as KAY/O.
  return at > 0 && isRole(role) ? { name: entry.slice(0, at).trim(), role } : { name: entry.trim(), role: null };
}

/** All agents, the added ones last. An added one the game list knows by now is dropped. */
export function allAgents(extra: string[]): Agent[] {
  const list = [...known];
  for (const agent of extra.map(readAgent)) if (agent.name && !list.some((a) => same(a.name, agent.name))) list.push(agent);
  return list;
}
export const isSkipped = (name: string, skip: string[]): boolean => skip.some((other) => same(other, name));
/** The agents the dice choose from. Without `roles` all of them. */
export const pool = ({ agentsExtra, agentsSkip }: { agentsExtra: string[]; agentsSkip: string[] }, roles?: readonly Role[]): Agent[] =>
  allAgents(agentsExtra).filter((a) => !isSkipped(a.name, agentsSkip) && (!roles || (a.role !== null && roles.includes(a.role))));

export const NAME_LENGTH = 24;
/** The list with one more agent, or undefined when there is nothing new. */
export function addAgent(extra: string[], agent: Agent): string[] | undefined {
  const name = [...agent.name.replace(/\s+/g, ' ').trim()].slice(0, NAME_LENGTH).join('').trim();
  return name && !allAgents(extra).some((a) => same(a.name, name)) ? [...extra, writeAgent({ name, role: agent.role })] : undefined;
}

/** Not the same as last time, unless there is no other. */
export function rollAgent(from: Agent[], last?: string, random: Random = randomBelow): Agent | undefined {
  const others = from.filter((a) => a.name !== last);
  const list = others.length ? others : from;
  return list.length ? list[random(list.length)] : undefined;
}

export const TEAM = { min: 2, max: 5 } as const;
/** From this size on every role is there at least once. */
const FULL_TEAM = ROLES.length;
const ATTEMPTS = 20;

function shuffled<T>(list: readonly T[], random: Random): T[] {
  const out = [...list];
  for (let i = out.length - 1; i > 0; i--) {
    const j = random(i + 1);
    [out[i], out[j]] = [out[j]!, out[i]!];
  }
  return out;
}

function drawTeam(from: Agent[], size: number, random: Random): Agent[] {
  const deck = shuffled(from, random);
  if (size < FULL_TEAM) return deck.slice(0, size);
  const needed = ROLES.flatMap((role) => deck.find((a) => a.role === role) ?? []);
  return shuffled([...needed, ...deck.filter((a) => !needed.includes(a))].slice(0, size), random);
}

/** One agent for every seat, none twice. Empty when there are too few. Nobody gets the agent of last time as long as luck allows. */
export function rollTeam(from: Agent[], size: number, last: readonly Agent[] = [], random: Random = randomBelow): Agent[] {
  if (from.length < size) return [];
  let team = drawTeam(from, size, random);
  for (let i = 0; i < ATTEMPTS && team.some((a, seat) => a.name === last[seat]?.name); i++) team = drawTeam(from, size, random);
  return team;
}

/** One line for the chat. Without any name only the agents. */
export const teamText = (team: Agent[], names: string[], seat: (n: number) => string): string => {
  const named = team.some((_, i) => names[i]?.trim());
  return team.map((a, i) => (named ? `${names[i]?.trim() || seat(i + 1)}: ${a.name}` : a.name)).join(', ');
};
