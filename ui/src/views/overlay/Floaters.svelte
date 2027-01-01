<script lang="ts">
  // Hearts, notes and sleepy z that rise from the companion. Pure CSS, each one removes itself.
  type Floater = 'heart' | 'note' | 'z';
  interface Item { id: number; kind: Floater; x: number; y: number; drift: number; size: number }

  let items = $state.raw<Item[]>([]);
  let next = 0;

  export function rise(kind: Floater, x: number, y: number, size: number): void {
    items = [...items.slice(-7), { id: next++, kind, x, y, size, drift: (Math.random() - 0.5) * size * 2.4 }];
  }
  const drop = (id: number) => (items = items.filter((i) => i.id !== id));
</script>

{#each items as i (i.id)}
  <span class={['floater', i.kind]} style:left="{i.x}px" style:top="{i.y}px" style:--drift="{i.drift}px" style:--s="{i.size}px" aria-hidden="true" onanimationend={() => drop(i.id)}>
    {#if i.kind === 'z'}z{:else}
      <svg viewBox="0 0 24 24" width={i.size} height={i.size}>
        {#if i.kind === 'heart'}<path d="M12 21C5 15.5 2 12 2 8.2C2 5 4.4 3 7 3C9.2 3 11 4.2 12 6C13 4.2 14.8 3 17 3C19.6 3 22 5 22 8.2C22 12 19 15.5 12 21Z" />
        {:else}<path d="M9 4.5L20 2V15.5A3.6 3 0 1 1 17.4 12.7V7L11.6 8.3V18.5A3.6 3 0 1 1 9 15.7Z" />{/if}
      </svg>
    {/if}
  </span>
{/each}

<style>
  .floater { position: absolute; pointer-events: none; animation: rise 1.7s ease-out forwards; will-change: transform, opacity; }
  .floater svg { display: block; margin: calc(var(--s) / -2); fill: var(--accent); stroke: rgb(var(--bg-rgb) / 0.55); stroke-width: 1.6; paint-order: stroke; }
  .z { animation-duration: 3s; color: var(--text); font: 700 var(--s) / 1 var(--font-display); -webkit-text-stroke: 3px var(--bg); paint-order: stroke fill; }
  @keyframes rise {
    0% { opacity: 0; transform: scale(0.3); }
    18% { opacity: 1; transform: translate(calc(var(--drift) * 0.2), calc(var(--s) * -0.6)) scale(1.1); }
    60% { opacity: 1; }
    100% { opacity: 0; transform: translate(var(--drift), calc(var(--s) * -3.6)) scale(0.85); }
  }
</style>
