<script lang="ts">
  import { formatDate } from '../../state/i18n.svelte';
  import { flag, text } from '../config';
  import { useMinutes, useSeconds } from '../data/now.svelte';
  import Dial from '../parts/Dial.svelte';
  import type { WidgetProps } from '../registry';

  let { widget }: WidgetProps = $props();
  const minute = useMinutes();
  const withSeconds = $derived(flag(widget, 'seconds'));
  const second = useSeconds(() => withSeconds);
  const now = $derived(new Date(withSeconds ? second.ms : minute.ms));
  type Marks = 'bars' | 'numerals' | 'roman' | 'dots' | 'bare';
</script>

<div class={['face', { bare: !flag(widget, 'surface') }]}>
  <Dial
    hours={now.getHours()}
    minutes={now.getMinutes()}
    seconds={withSeconds ? now.getSeconds() : null}
    marks={text(widget, 'dial') as Marks}
    day={flag(widget, 'date') ? now.getDate() : null}
    disc={!flag(widget, 'surface')}
    label={formatDate(now, { hour: '2-digit', minute: '2-digit' })}
  />
</div>

<style>
  .face { width: 100cqmin; height: 100cqmin; margin: auto; padding: 7cqmin; position: absolute; inset: 0; }
  .bare { padding: 0; }
</style>
