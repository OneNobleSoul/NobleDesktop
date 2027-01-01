<script lang="ts">
  import Dices from '@lucide/svelte/icons/dices';
  import { attempt } from '../../components/toast.svelte';
  import { pool, rollAgent, ROLES, type Agent, type Role } from '../../games/agents';
  import { roleInfo } from '../../games/roles';
  import { Roller } from '../../games/roller.svelte';
  import { call } from '../../ipc';
  import { app } from '../../state/app.svelte';
  import { local, translator } from '../../state/i18n.svelte';
  import { isPreview } from '../context';
  import { fit } from '../parts/fit';
  import Hint from '../parts/Hint.svelte';
  import type { WidgetProps } from '../registry';

  let { widget, onconfig }: WidgetProps = $props();
  const t = translator({
    roll: ['Würfeln', 'Roll'], again: ['Noch einmal würfeln', 'Roll again'], who: ['Wen spielst du?', 'Who do you play?'],
    filter: ['Nur eine Rolle', 'Only one role'], only: ['Nur {role}', 'Only {role}'],
    nobody: ['Niemand übrig', 'Nobody left'], choose: ['Auswählen', 'Choose'],
  });

  const preview = isPreview();
  const roller = new Roller<Agent>();
  const only = $derived(ROLES.find((role) => role === widget.config.role));
  const from = $derived(pool(app.settings.games, only && [only]));
  const shown = $derived<Agent | undefined>(preview ? { name: 'Jett', role: 'duelist' } : roller.face);
  const role = $derived(shown?.role && roleInfo[shown.role]);
  const name = $derived(shown?.name ?? t('roll'));
  /** The size of the letters stays the same for all names of the game. */
  const longest = 'Brimstone';

  const roll = () => roller.roll(rollAgent(from, roller.last?.name)!, () => rollAgent(from)!);
  const filter = (next: Role) => onconfig({ role: next === only ? '' : next });
  const choose = () => void attempt(() => call('open_hub', { page: 'games', tab: 'agents' }));
  $effect(() => () => roller.clear());
</script>

<div class="agents">
  {#if from.length || preview}
    <button type="button" class={['roll', { rolling: roller.rolling, start: !shown }]} title={t(shown ? 'again' : 'roll')} onclick={roll}>
      <span class="dice"><Dices aria-hidden="true" /></span>
      <span class="text" aria-hidden={roller.rolling}>
        <strong {@attach fit(name.length > longest.length ? name : longest)}>{name}</strong>
        <span class="role">{#if role}{local(role.name)}{:else if !shown}{t('who')}{/if}</span>
      </span>
    </button>
  {:else}
    <Hint icon={Dices} text={t('nobody')} action={{ label: t('choose'), run: choose }} />
  {/if}
  <div class="roles" role="group" aria-label={t('filter')}>
    {#each ROLES as id (id)}
      {const Icon = $derived(roleInfo[id].icon)}
      {const label = $derived(t('only', { role: local(roleInfo[id].plural) }))}
      <button type="button" aria-pressed={id === only} aria-label={label} title={label} onclick={() => filter(id)}><Icon /></button>
    {/each}
  </div>
  <p class="spoken" aria-live="polite">{#if !roller.rolling && roller.face}{roller.face.name}{#if role}, {local(role.name)}{/if}{/if}</p>
</div>

<style>
  .agents { position: absolute; inset: 0; display: flex; flex-direction: column; gap: min(6cqh, 16px); padding: var(--pad); }
  .roll { flex: 1; min-height: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: min(5cqh, 16px); margin: -6px; padding: 6px; border: 0; border-radius: 14px; background: none; text-align: center; transition: background 0.15s; }
  .roll:hover { background: var(--hover); }
  .roll:active .dice { scale: 0.92; }
  .dice { flex: none; display: grid; place-items: center; width: clamp(40px, 26cqmin, 96px); aspect-ratio: 1; border-radius: 50%; background: var(--accent); color: var(--on-accent); transition: scale 0.15s var(--ease); }
  .dice :global(svg) { width: 56%; height: 56%; stroke-width: 1.8; }
  .rolling .dice { animation: tumble 0.6s cubic-bezier(0.3, 0.2, 0.2, 1); }
  @keyframes tumble { 50% { scale: 1.12; } to { rotate: 360deg; } }
  .text { min-width: 0; max-width: 100%; display: grid; }
  strong { font: 720 clamp(15px, min((100cqw - 2 * var(--pad)) / var(--em, 5.4), 17cqh), 68px)/1.1 var(--font-display); letter-spacing: -0.02em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-block: -0.15em; padding-block: 0.15em; }
  .role { min-height: 1.35em; color: var(--muted); font-size: clamp(13px, 7cqmin, 20px); font-weight: 550; line-height: 1.35; white-space: nowrap; }
  .roles { flex: none; display: flex; justify-content: center; gap: clamp(3px, 2cqw, 10px); }
  .roles button { display: grid; place-items: center; width: clamp(24px, 13cqmin, 38px); aspect-ratio: 1; padding: 0; border: 0; border-radius: 30%; background: none; color: var(--muted); }
  .roles button:hover { background: var(--hover); color: var(--text); }
  .roles [aria-pressed='true'], .roles [aria-pressed='true']:hover { background: rgb(var(--accent-rgb) / 0.28); color: var(--text); }
  .roles :global(svg) { width: 62%; height: 62%; }
  .spoken { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }

  /* Too low for all of it: before the first roll the dice, then the agent. */
  @container (max-height: 139px) {
    .dice, .start .role { display: none; }
    .start .dice { display: grid; width: 28px; }
    .start { flex-direction: row; gap: 6px; }
    .start strong { font-size: clamp(13px, (100cqw - 2 * var(--pad) - 34px) / var(--em, 5.4), 24px); }
  }
  @container (max-height: 95px) or ((max-height: 139px) and (max-width: 209px)) { .agents > :global(.hint p) { display: none; } }
  @container (max-width: 169px) { .start .role { display: none; } }
  @container (max-width: 134px) {
    .start .text { display: none; }
    .start .dice { width: clamp(24px, 38cqh, 40px); }
    .roll { padding-inline: 0; }
    strong { font-size: clamp(12px, (100cqw - 2 * var(--pad)) / var(--em, 5.4), 20px); }
    .roles { gap: 0; margin-inline: -6px; }
  }
  @container (max-height: 199px) { .agents > :global(.hint .icon) { display: none; } }
  @container (min-aspect-ratio: 17/10) {
    .agents { flex-direction: row; align-items: center; gap: 12px; }
    .roll { align-self: stretch; flex-direction: row; justify-content: flex-start; gap: max(10px, 4cqw); text-align: left; }
    .dice, .start .dice { display: grid; width: clamp(36px, 38cqh, 128px); }
    strong { font-size: clamp(15px, min((94cqw - 2 * var(--pad) - 38cqh - 64px) / var(--em, 5.4), 26cqh), 76px); }
    .role { font-size: clamp(13px, 9cqh, 22px); }
    .roles { display: grid; grid-template-columns: auto auto; }
  }
  @container (min-aspect-ratio: 17/10) and (max-width: 209px) {
    .dice, .start .text { display: none; }
    .agents { gap: 6px; }
    .roll { padding-inline: 0; }
    strong { font-size: clamp(12px, (100cqw - 2 * var(--pad) - 54px) / var(--em, 5.4), 18px); }
  }
</style>
