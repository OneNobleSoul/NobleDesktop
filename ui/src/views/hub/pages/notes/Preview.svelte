<script lang="ts">
  import { attempt } from '$lib/components/toast.svelte';
  import { call } from '$lib/ipc';
  import { translator } from '$lib/state/i18n.svelte';
  import { parseMarkdown, toggleBox, type Inline } from '$lib/widgets/data/markdown';
  import Check from '../../parts/Check.svelte';

  interface Props { source: string; onchange: (source: string) => void }
  let { source, onchange }: Props = $props();
  const t = translator({ empty: ['Diese Notiz ist noch leer.', 'This note is still empty.'], done: ['Erledigt', 'Done'] });
  const blocks = $derived(parseMarkdown(source));
</script>

{#snippet inline(nodes: Inline[])}
  {#each nodes as node, i (i)}
    {#if node.type === 'text'}{node.text}
    {:else if node.type === 'code'}<code>{node.text}</code>
    {:else if node.type === 'strong'}<strong>{@render inline(node.children)}</strong>
    {:else if node.type === 'em'}<em>{@render inline(node.children)}</em>
    {:else if node.type === 'del'}<del>{@render inline(node.children)}</del>
    {:else if node.type === 'link'}<a href={node.href} title={node.href} onclick={(e) => { e.preventDefault(); void attempt(() => call('open_url', { url: node.href })); }}>{@render inline(node.children)}</a>{/if}
  {/each}
{/snippet}

<div class="text selectable">
  {#each blocks as b, i (i)}
    {#if b.type === 'heading'}
      <svelte:element this={`h${b.level + 1}`} class="h{b.level}">{@render inline(b.content)}</svelte:element>
    {:else if b.type === 'list'}
      <ul>
        {#each b.items as item (item.line)}
          <li class={{ box: item.checked !== null, done: item.checked === true }} style:margin-left="{item.depth * 24}px">
            {#if item.checked !== null}<Check checked={item.checked} label={t('done')} onchange={() => onchange(toggleBox(source, item.line))} />{:else}<b>{item.marker || '•'}</b>{/if}
            <span>{@render inline(item.content)}</span>
          </li>
        {/each}
      </ul>
    {:else if b.type === 'code'}
      <pre>{b.text}</pre>
    {:else if b.type === 'rule'}
      <hr />
    {:else}
      <p class={{ quote: b.type === 'quote' }}>{#each b.lines as line, n (n)}{#if n}<br />{/if}{@render inline(line)}{/each}</p>
    {/if}
  {:else}
    <p class="empty">{t('empty')}</p>
  {/each}
</div>

<style>
  .text { max-width: 76ch; padding-bottom: 32px; overflow-y: auto; font-size: 16px; line-height: 1.65; }
  .text > :global(* + *) { margin-top: 14px; }
  .h1 { font: 700 24px/1.3 var(--font-display); }
  .h2 { font: 680 20px/1.3 var(--font-display); }
  .h3 { font: 650 17px/1.4 var(--font-display); }
  ul { padding: 0; list-style: none; }
  li { display: flex; gap: 12px; padding: 2px 0; }
  li.box { align-items: center; }
  li b { min-width: 12px; color: var(--accent); }
  .done span { color: var(--muted); text-decoration: line-through; }
  code, pre { font-family: 'JetBrains Mono Variable', monospace; font-size: 0.9em; }
  code { padding: 1px 6px; border-radius: 6px; background: var(--hover); }
  pre { padding: 14px 16px; border-radius: var(--r-tile); background: rgb(var(--bg-rgb) / 0.55); overflow-x: auto; }
  hr { width: 100%; border: 0; border-top: 1px solid var(--line); }
  .quote { padding-left: 16px; box-shadow: inset 3px 0 var(--accent2); color: var(--muted); }
  .empty { color: var(--muted); }
</style>
