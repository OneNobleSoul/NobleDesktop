<script lang="ts">
  // One row for every player: the name, which is only kept while this is open, and the agent.
  import Field from '$lib/components/Field.svelte';
  import Segmented from '$lib/components/Segmented.svelte';
  import TextField from '$lib/components/TextField.svelte';
  import { TEAM, type Agent } from '$lib/games/agents';
  import { roleInfo } from '$lib/games/roles';
  import { local, translator } from '$lib/state/i18n.svelte';

  interface Props { team: Agent[] | undefined; rolling: boolean; names: string[]; size: number; onsize: (size: number) => void; onname: (seat: number, name: string) => void }
  let { team, rolling, names, size, onsize, onname }: Props = $props();
  const t = translator({
    size: ['Wie viele seid ihr?', 'How many are you?'],
    sizeHint: ['Ab vier Spielern ist jede Rolle mindestens einmal dabei, wenn ihr unten keine ganz abwählt.', 'From four players on every role is there at least once, unless you deselect a whole role below.'],
    name: ['Name von Spieler {n}', 'Name of player {n}'], placeholder: ['Spieler {n}', 'Player {n}'],
    names: ['Namen sind freiwillig und werden nicht gespeichert.', 'Names are optional and are not saved.'],
  });
  const sizes = Array.from({ length: TEAM.max - TEAM.min + 1 }, (_, i) => String(TEAM.min + i)).map((n) => ({ value: n, label: n }));
</script>

<div>
  <Field label={t('size')} hint={t('sizeHint')}><Segmented label={t('size')} value={String(size)} options={sizes} onchange={(next) => onsize(Number(next))} /></Field>
  <ol>
    {#each { length: size }, i}
      {const agent = $derived(team?.[i])}
      {const role = $derived(agent?.role && roleInfo[agent.role])}
      <li>
        <TextField bind:value={() => names[i] ?? '', (name) => onname(i, name)} label={t('name', { n: i + 1 })} placeholder={t('placeholder', { n: i + 1 })} maxlength={24} />
        <strong aria-hidden={rolling}>{agent?.name ?? '?'}</strong>
        <span aria-hidden={rolling}>{#if role}<role.icon />{local(role.name)}{/if}</span>
      </li>
    {/each}
  </ol>
  <p>{t('names')}</p>
</div>

<style>
  ol { margin: 0; padding: 0; list-style: none; border-top: 1px solid var(--line); }
  li { display: grid; grid-template-columns: minmax(0, 220px) minmax(0, 1fr) 120px; align-items: center; gap: 20px; min-height: 52px; }
  li + li { border-top: 1px solid var(--line); }
  strong { font: 680 20px/1.4 var(--font-display); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  li > span:last-child { display: flex; align-items: center; gap: 8px; color: var(--muted); }
  li :global(svg) { flex: none; width: 17px; height: 17px; }
  p { margin-top: 8px; color: var(--muted); font-size: 13px; }
</style>
