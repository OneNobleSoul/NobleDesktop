<script lang="ts">
  import Clock from '@lucide/svelte/icons/clock';
  import Plus from '@lucide/svelte/icons/plus';
  import X from '@lucide/svelte/icons/x';
  import Button from '$lib/components/Button.svelte';
  import Field from '$lib/components/Field.svelte';
  import IconButton from '$lib/components/IconButton.svelte';
  import Select from '$lib/components/Select.svelte';
  import Toggle from '$lib/components/Toggle.svelte';
  import { app, patch } from '$lib/state/app.svelte';
  import { local, translator } from '$lib/state/i18n.svelte';
  import { readableOn } from '$lib/theme';
  import type { AutoLookRule } from '$lib/types';
  import Empty from '../../parts/Empty.svelte';
  import TimeInput from '../../parts/TimeInput.svelte';
  import DayPicker from './DayPicker.svelte';
  import { library } from './library.svelte';
  import { daySpans, nextLook, nextTimes, ruleAt } from './rules';

  interface Props { selected: string; onselect: (lookId: string) => void }
  let { selected, onselect }: Props = $props();

  const t = translator({
    enable: ['Look nach Uhrzeit wechseln', 'Change the look by time'],
    hint: ['Was du von Hand änderst, bleibt bis zum nächsten Wechsel.', 'Changes you make by hand stay until the next switch.'],
    empty: ['Noch keine Regel', 'No rule yet'],
    emptyText: ['Zum Beispiel tagsüber hell und abends dunkel.', 'For example light during the day and dark in the evening.'],
    add: ['Regel hinzufügen', 'Add rule'],
    look: ['Look', 'Look'], from: ['Von', 'From'], to: ['Bis', 'To'], until: ['bis', 'to'],
    remove: ['Regel entfernen', 'Remove rule'],
    order: ['Überschneiden sich Regeln, gilt die obere.', 'When rules overlap, the upper one counts.'],
    day: ['Verteilung über den Tag', 'Spread over the day'],
    now: ['jetzt', 'now'],
  });

  let now = $state(new Date());
  $effect(() => {
    const tick = setInterval(() => (now = new Date()), 30_000);
    return () => clearInterval(tick);
  });

  const auto = $derived(app.settings.autoLook);
  const running = $derived(auto.enabled ? ruleAt(auto.rules, now) : undefined);
  const lookOf = (id: string) => library.looks.find((l) => l.id === id);
  const options = $derived(library.looks.map((l) => ({ value: l.id, label: local(l.name) })));

  const save = (rules: AutoLookRule[]) => patch({ autoLook: { rules: $state.snapshot(rules) } });
  const change = (id: string, part: Partial<AutoLookRule>) => save(auto.rules.map((r) => (r.id === id ? { ...r, ...part } : r)));

  function add(): void {
    if (!auto.rules.length) patch({ autoLook: { enabled: true } });
    save([...auto.rules, { id: crypto.randomUUID(), lookId: nextLook(auto.rules, library.looks, selected), days: [], ...nextTimes(auto.rules) }]);
  }
</script>

<div class="auto">
  <Field label={t('enable')} hint={t('hint')}>
    <Toggle checked={auto.enabled} label={t('enable')} onchange={(enabled) => patch({ autoLook: { enabled } })} />
  </Field>

  {#if auto.rules.length}
    <div class="day" role="img" aria-label={t('day')}>
      {#each [...auto.rules].reverse() as rule (rule.id)}
        {const look = $derived(lookOf(rule.lookId))}
        {#if look}
          {#each daySpans(rule) as span (span.start)}
            <i style:left="{span.start * 100}%" style:width="{(span.end - span.start) * 100}%" style:background="linear-gradient({look.appearance.palette.bg}, {look.appearance.palette.surface})" style:color={readableOn(look.appearance.palette.bg)}>
              <b style:background={look.appearance.palette.accent}></b><span>{local(look.name)}</span>
            </i>
          {/each}
        {/if}
      {/each}
      <em style:left="{((now.getHours() * 60 + now.getMinutes()) / 1440) * 100}%" title={t('now')}></em>
    </div>
    <div class="scale" aria-hidden="true">{#each [0, 6, 12, 18, 24] as hour (hour)}<span>{hour}</span>{/each}</div>
    <ol>
      {#each auto.rules as rule (rule.id)}
        <li class={{ running: running?.id === rule.id }}>
          <div>
            <Select value={rule.lookId} {options} label={t('look')} onchange={(lookId) => { change(rule.id, { lookId }); onselect(lookId); }} />
            <IconButton label={t('remove')} onclick={() => save(auto.rules.filter((r) => r.id !== rule.id))}><X /></IconButton>
          </div>
          <div>
            <TimeInput label={t('from')} value={rule.from} onchange={(from) => change(rule.id, { from })} />
            {t('until')}
            <TimeInput label={t('to')} value={rule.to} onchange={(to) => change(rule.id, { to })} />
          </div>
          <DayPicker days={rule.days} onchange={(days) => change(rule.id, { days })} />
        </li>
      {/each}
    </ol>
    <Button onclick={add}><Plus />{t('add')}</Button>
    {#if auto.rules.length > 1}<p>{t('order')}</p>{/if}
  {:else}
    <Empty icon={Clock} title={t('empty')} text={t('emptyText')}><Button variant="primary" onclick={add}><Plus />{t('add')}</Button></Empty>
  {/if}
</div>

<style>
  .auto { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; justify-items: start; align-content: start; }
  .auto > :global(.row), .auto > :global(.empty) { justify-self: stretch; }
  .day { position: relative; width: 100%; height: 56px; border-radius: var(--r-tile); background: var(--hover); overflow: hidden; }
  .day i { position: absolute; inset-block: 0; display: flex; align-items: center; gap: 8px; padding: 0 10px; overflow: hidden; font-style: normal; font-size: 13px; font-weight: 600; }
  .day b { flex: none; width: 9px; height: 9px; border-radius: 5px; }
  .day span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .day em { position: absolute; inset-block: 0; width: 2px; margin-left: -1px; background: var(--accent); box-shadow: 0 0 0 1px var(--surface); }
  .scale { display: flex; justify-content: space-between; width: 100%; margin-top: -8px; color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; }
  ol { display: grid; width: 100%; margin: 0; padding: 0; list-style: none; }
  li { display: grid; gap: 10px; padding: 16px 0 16px 14px; border-top: 1px solid var(--line); box-shadow: inset 3px 0 transparent; }
  li.running { box-shadow: inset 3px 0 var(--accent); }
  li div { display: flex; align-items: center; gap: 8px; }
  li div:first-child { justify-content: space-between; }
  p { color: var(--muted); font-size: 13px; }
</style>
