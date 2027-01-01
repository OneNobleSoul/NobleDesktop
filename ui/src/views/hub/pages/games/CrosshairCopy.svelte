<script lang="ts">
  import Check from '@lucide/svelte/icons/check';
  import Copy from '@lucide/svelte/icons/copy';
  import Button from '$lib/components/Button.svelte';
  import { translator } from '$lib/state/i18n.svelte';

  interface Props { /** Of the crosshair, when there are several. */ name?: string; size?: 'sm' | 'md'; copied: boolean; oncopy: () => void }
  let { name, size = 'md', copied, oncopy }: Props = $props();
  const t = translator({ copy: ['Code kopieren', 'Copy code'], copyOf: ['Code von „{name}“ kopieren', 'Copy the code of “{name}”'], copied: ['Kopiert', 'Copied'] });
</script>

<span class={size}>
  <Button {size} aria-label={name && !copied ? t('copyOf', { name }) : undefined} onclick={oncopy}>{#if copied}<Check />{t('copied')}{:else}<Copy />{t('copy')}{/if}</Button>
  <span class="spoken" role="status">{copied ? t('copied') : ''}</span>
</span>

<style>
  span { position: relative; margin-right: auto; }
  span :global(.btn) { min-width: 146px; }
  .sm :global(.btn) { min-width: 128px; }
  .spoken { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
