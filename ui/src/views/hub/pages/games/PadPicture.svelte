<script lang="ts">
  // Mouse pad from above with the way of the mouse for a full turn, drawn to scale.
  import { PAD_CM, places } from '$lib/games/sensitivity';
  import { formatNumber, translator } from '$lib/state/i18n.svelte';

  interface Props { cm: number }
  let { cm }: Props = $props();
  const t = translator({
    turn: ['{n} cm für eine volle Drehung', '{n} cm for a full turn'],
    pad: ['{n} cm Mauspad', '{n} cm mouse pad'],
  });
  const MARGIN = 7;
  /** Beyond that the way runs out of the picture, otherwise the pad would become a dot. */
  const WIDEST = 5 * PAD_CM;
  const wanted = $derived(Math.max(PAD_CM, cm) + MARGIN);
  const span = $derived(Math.min(WIDEST, wanted));
  const way = $derived(Math.min(cm, 2 * WIDEST));
  const turn = $derived(t('turn', { n: formatNumber(cm, places(cm)) }));
  const pad = t('pad', { n: PAD_CM });
</script>

<div class={['picture', { cut: wanted > WIDEST }]} role="img" aria-label="{turn}, {pad}">
  <div class="scene" style:--span={span} style:--pad-cm={PAD_CM} style:--way={way}>
    <div class="pad"></div>
    <div class="way"><i class="mouse start"></i><i class="mouse"></i></div>
    <div class="line"><span>{turn}</span></div>
    <div class="line width"><span>{pad}</span></div>
  </div>
</div>

<style>
  .picture { container-type: inline-size; overflow: hidden; }
  .cut { mask: linear-gradient(90deg, transparent, #000 15% 85%, transparent); }
  /* --u is one centimetre. */
  .scene { --u: calc(100cqw / var(--span)); display: grid; grid-template: 33cqw auto auto / 100%; justify-items: center; align-items: end; gap: 8px; }
  .pad, .way { grid-area: 1 / 1; }
  .pad { width: calc(var(--pad-cm) * var(--u)); height: min(100%, 40 * var(--u)); border-radius: max(5px, 1.2 * var(--u)); background: rgb(var(--text-rgb) / 0.08); box-shadow: inset 0 0 0 1px rgb(var(--text-rgb) / 0.14); }
  .way { position: relative; justify-self: start; left: calc(50cqw - var(--way) * var(--u) / 2); width: calc(var(--way) * var(--u)); height: min(100%, 40 * var(--u)); }
  .mouse { position: absolute; left: 100%; top: 50%; width: calc(6.4 * var(--u)); height: calc(12 * var(--u)); translate: -50% -50%; border-radius: 50% / 38%; background: var(--accent); }
  .mouse::after { content: ''; position: absolute; left: 50%; top: 16%; width: 12%; height: 20%; translate: -50%; border-radius: 9px; background: var(--on-accent); }
  .start { left: 0; background: color-mix(in srgb, var(--accent) 24%, var(--surface)); }
  .start::after { opacity: 0.35; }
  .line { position: relative; justify-self: start; left: calc(50cqw - var(--way) * var(--u) / 2); width: calc(var(--way) * var(--u)); height: 26px; color: var(--accent); }
  .line::before { content: ''; position: absolute; inset: 0 0 auto; height: 9px; border: solid currentColor; border-width: 0 2px; background: linear-gradient(currentColor, currentColor) 50% / 100% 2px no-repeat; }
  .line span { position: absolute; left: 50%; top: 9px; translate: -50%; color: var(--text); font-size: 13px; font-weight: 600; line-height: 18px; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .width { --way: var(--pad-cm); color: rgb(var(--text-rgb) / 0.4); }
  .width span { color: var(--muted); font-weight: 500; }
</style>
