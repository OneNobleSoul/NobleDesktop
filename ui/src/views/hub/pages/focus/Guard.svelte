<script lang="ts">
  import Field from '$lib/components/Field.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { translator } from '$lib/state/i18n.svelte';
  import type { GuardAction, Settings } from '$lib/types';
  import Chips from '../../parts/Chips.svelte';
  import Choices from '../../parts/Choices.svelte';
  import Range from '../../parts/Range.svelte';
  import Section from '../../parts/Section.svelte';

  const t = translator({
    on: ['Wächter einschalten', 'Switch on the guard'],
    onHint: ['Er liest nur Fenstertitel und Programmnamen, und nur auf diesem PC.', 'It only reads window titles and program names, and only on this PC.'],
    focus: ['Nur während einer Fokussitzung', 'Only during a focus session'],
    grace: ['Bedenkzeit', 'Grace period'], graceHint: ['So lange darfst du kurz nachsehen, bevor etwas passiert.', 'This is how long you may take a quick look before anything happens.'],
    seconds: ['{n} s', '{n} s'],
    what: ['Wenn du abschweifst', 'When you drift off'],
    nudge: ['Anstupsen', 'Nudge'], nudgeText: ['Dein Begleiter meldet sich, sonst passiert nichts.', 'Your companion speaks up, nothing else happens.'],
    closeTab: ['Tab schließen', 'Close the tab'], closeTabText: ['Schließt den Browser-Tab, dessen Titel passt. Andere Programme bleiben offen.', 'Closes the browser tab with the matching title. Other programs stay open.'],
    minimize: ['Fenster minimieren', 'Minimise the window'], minimizeText: ['Das Fenster verschwindet in die Taskleiste, nichts geht verloren.', 'The window goes to the taskbar, nothing gets lost.'],
    words: ['Stichwörter im Fenstertitel', 'Keywords in the window title'], wordsHint: ['Zählt nur als ganzes Wort. Groß und klein ist egal.', 'Counts as a whole word only. Capitals do not matter.'],
    wordPlaceholder: ['Zum Beispiel YouTube', 'For example YouTube'], wordsEmpty: ['Ohne Stichwörter achtet der Wächter nur auf Programme.', 'Without keywords the guard only watches programs.'],
    programs: ['Programme', 'Programs'], programPlaceholder: ['Zum Beispiel steam.exe', 'For example steam.exe'], programsEmpty: ['Noch keine Programme eingetragen.', 'No programs entered yet.'],
    programError: ['Bitte den Namen der Datei angeben, zum Beispiel steam.exe.', 'Please enter the file name, for example steam.exe.'],
  });

  const g = $derived(app.settings.guard);
  const set = (guard: Partial<Settings['guard']>) => patch({ guard });
  const actions: GuardAction[] = ['nudge', 'closeTab', 'minimize'];

  function process(input: string): { value: string } | { error: string } {
    const name = input.trim().toLowerCase();
    if (/[\\/:*?"<>|]/.test(name)) return { error: t('programError') };
    return { value: name.endsWith('.exe') ? name : `${name}.exe` };
  }
</script>

<div class="columns">
  <div class="column">
    <Section id="guard">
      <div>
        <Field label={t('on')} hint={t('onHint')}><Toggle checked={app.settings.modules.guard} label={t('on')} onchange={(guard) => patch({ modules: { guard } })} /></Field>
        <Field label={t('focus')}><Toggle checked={g.onlyDuringFocus} label={t('focus')} onchange={(onlyDuringFocus) => set({ onlyDuringFocus })} /></Field>
        <Field label={t('grace')} hint={t('graceHint')}><Range label={t('grace')} value={g.graceSec} min={3} max={120} format={(n) => t('seconds', { n })} oninput={(graceSec) => set({ graceSec })} /></Field>
      </div>
    </Section>
    <Section title={t('what')} id="action">
      <Choices label={t('what')} value={g.action} options={actions.map((id) => ({ value: id, label: t(id), text: t(`${id}Text`) }))} onchange={(action) => set({ action })} />
    </Section>
  </div>
  <div class="column">
    <Section title={t('words')} hint={t('wordsHint')} id="keywords">
      <Chips values={g.keywords} label={t('words')} placeholder={t('wordPlaceholder')} empty={t('wordsEmpty')} onchange={(keywords) => set({ keywords })} />
    </Section>
    <Section title={t('programs')} id="processes">
      <Chips values={g.processes} label={t('programs')} placeholder={t('programPlaceholder')} empty={t('programsEmpty')} parse={process} onchange={(processes) => set({ processes })} />
    </Section>
  </div>
</div>

<style>
  .columns { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 34px 56px; align-items: start; }
  .column { display: grid; grid-template-columns: minmax(0, 1fr); gap: 34px; }
  @container sheet (max-width: 900px) { .columns { grid-template-columns: minmax(0, 1fr); } }
</style>
