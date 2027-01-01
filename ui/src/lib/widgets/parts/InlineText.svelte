<script lang="ts">
  import Self from './InlineText.svelte';
  import { attempt } from '../../components/toast.svelte';
  import { call } from '../../ipc';
  import type { Inline } from '../data/markdown';

  let { nodes }: { nodes: Inline[] } = $props();

  function open(e: MouseEvent, url: string): void {
    e.preventDefault();
    e.stopPropagation();
    void attempt(() => call('open_url', { url }));
  }
</script>

{#each nodes as node, i (i)}{#if node.type === 'text'}{node.text}{:else if node.type === 'code'}<code>{node.text}</code>{:else if node.type === 'strong'}<strong><Self nodes={node.children} /></strong>{:else if node.type === 'em'}<em><Self nodes={node.children} /></em>{:else if node.type === 'del'}<del><Self nodes={node.children} /></del>{:else if node.type === 'link'}<a href={node.href} onclick={(e) => open(e, node.href)}><Self nodes={node.children} /></a>{/if}{/each}

<style>
  strong { font-weight: 700; }
  a { color: inherit; text-decoration-color: var(--accent); text-underline-offset: 2px; overflow-wrap: anywhere; }
  code { padding: 0.1em 0.35em; border-radius: 5px; background: color-mix(in srgb, var(--text) 10%, transparent); font: 0.92em 'JetBrains Mono Variable', monospace; }
</style>
