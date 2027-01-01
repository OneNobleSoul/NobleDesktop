<script lang="ts">
  // The stage of a note as a symbol and a word. A click opens the list of stages.
  import { translator } from '$lib/state/i18n.svelte';
  import { NOTE_STAGES, type NoteStage } from '$lib/types';
  import StageIcon from './StageIcon.svelte';
  import { stageName } from './stages';

  interface Props { stage: NoteStage; onchange: (stage: NoteStage) => void }
  let { stage, onchange }: Props = $props();
  const t = translator({ stage: ['Status', 'Stage'] });
</script>

<label>
  <StageIcon {stage} />
  <select value={stage} aria-label={t('stage')} title={t('stage')} onchange={(e) => onchange(e.currentTarget.value as NoteStage)}>
    {#each NOTE_STAGES as id (id)}<option value={id}>{stageName(id)}</option>{/each}
  </select>
</label>

<style>
  label { position: relative; display: inline-flex; align-items: center; min-width: 0; color: var(--muted); font-weight: 600; }
  label:hover { color: var(--text); }
  label > :global(:first-child) { position: absolute; left: var(--pad-x, 0px); pointer-events: none; }
  select { max-width: 100%; height: 100%; padding: 0 var(--pad-x, 0px) 0 calc(20px + var(--pad-x, 0px)); border: 0; border-radius: inherit; background: transparent; appearance: none; field-sizing: content; text-overflow: ellipsis; }
  option { background: var(--surface); color: var(--text); }
</style>
