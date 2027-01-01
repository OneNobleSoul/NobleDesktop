<script lang="ts">
  // Shows a note. Works on the data of markdown.ts, there is no way for HTML to get in.
  import Check from '@lucide/svelte/icons/check';
  import { parseMarkdown } from '../data/markdown';
  import InlineText from './InlineText.svelte';

  interface Props { source: string; /** Called with the line of a checkbox. */ ontick?: (line: number) => void; tickLabel?: string }
  let { source, ontick, tickLabel = '' }: Props = $props();
  const blocks = $derived(parseMarkdown(source));
</script>

<div class="markdown">
  {#each blocks as block, i (i)}
    {#if block.type === 'heading'}
      <svelte:element this={`h${block.level + 2}`} class="h{block.level}"><InlineText nodes={block.content} /></svelte:element>
    {:else if block.type === 'list'}
      <ul>
        {#each block.items as item (item.line)}
          <li class={{ checked: item.checked }} style:margin-left="{item.depth * 1.2}em">
            {#if item.checked !== null}
              <button type="button" role="checkbox" aria-checked={item.checked} aria-label={tickLabel} disabled={!ontick} onclick={(e) => { e.stopPropagation(); ontick?.(item.line); }}><Check /></button>
            {:else}
              <i aria-hidden="true">{item.marker || '•'}</i>
            {/if}
            <span><InlineText nodes={item.content} /></span>
          </li>
        {/each}
      </ul>
    {:else if block.type === 'code'}
      <pre>{block.text}</pre>
    {:else if block.type === 'rule'}
      <hr />
    {:else}
      <svelte:element this={block.type === 'quote' ? 'blockquote' : 'p'}>
        {#each block.lines as line, n (n)}{#if n}<br />{/if}<InlineText nodes={line} />{/each}
      </svelte:element>
    {/if}
  {/each}
</div>

<style>
  .markdown { display: grid; gap: 0.6em; line-height: 1.45; overflow-wrap: anywhere; }
  .h1, .h2, .h3 { font-family: var(--font-display); font-weight: 650; line-height: 1.2; letter-spacing: -0.01em; }
  .h1 { font-size: 1.35em; }
  .h2 { font-size: 1.18em; }
  .h3 { font-size: 1.05em; }
  ul { margin: 0; padding: 0; list-style: none; display: grid; gap: 0.28em; }
  li { display: flex; gap: 0.55em; }
  li > span { min-width: 0; }
  li i { flex: none; min-width: 0.8em; font-style: normal; color: var(--muted); font-variant-numeric: tabular-nums; }
  li button { flex: none; display: grid; place-items: center; width: 17px; height: 17px; margin-top: 0.12em; padding: 0; border: 0; border-radius: 5px; background: none; box-shadow: inset 0 0 0 1.5px color-mix(in srgb, var(--text) 45%, transparent); color: transparent; }
  li button :global(svg) { width: 12px; height: 12px; stroke-width: 3.4; }
  li button[aria-checked='true'] { background: var(--accent); color: var(--on-accent); box-shadow: none; }
  .checked > span { color: var(--muted); text-decoration: line-through; text-decoration-color: color-mix(in srgb, var(--text) 35%, transparent); }
  blockquote { margin: 0; padding-left: 0.8em; border-left: 3px solid var(--accent); color: var(--muted); }
  pre { margin: 0; padding: 0.6em 0.8em; border-radius: 9px; background: color-mix(in srgb, var(--text) 8%, transparent); font: 0.9em/1.5 'JetBrains Mono Variable', monospace; white-space: pre-wrap; }
  hr { width: 100%; margin: 0.2em 0; border: 0; border-top: 1px solid color-mix(in srgb, var(--text) 18%, transparent); }
</style>
